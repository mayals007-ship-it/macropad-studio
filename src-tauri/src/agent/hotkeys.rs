use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use parking_lot::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
};

use macropad_core::config::{Binding, Concurrency, Config};
use macropad_core::script::{concurrency_decision, Runner, StartDecision, StdSleeper};
use macropad_core::trigger::{
    agent_bindings, resolve_layer_switch, should_throttle, AgentTarget,
};

use crate::agent::layers;
use crate::executor::{execute_native_action, TauriExecutor};
use crate::state::AppState;

#[derive(Clone)]
enum TriggerTarget {
    Script {
        script_id: String,
        is_rotation: bool,
    },
    /// A physical pad control routed through the active virtual layer. Knob
    /// detents are not throttled so volume/scroll steps stay responsive.
    Control {
        control_id: String,
    },
}

impl TriggerTarget {
    fn is_rotation(&self) -> bool {
        matches!(self, Self::Script { is_rotation: true, .. })
    }
}

#[derive(Clone)]
struct Runtime {
    running: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    last_fire: Arc<Mutex<HashMap<u32, Instant>>>,
}

impl Runtime {
    fn new() -> Self {
        Self {
            running: Arc::new(Mutex::new(HashMap::new())),
            last_fire: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

enum AgentCommand {
    Reload {
        config: Box<Config>,
        reply: Sender<Vec<String>>,
    },
    #[allow(dead_code)]
    Stop,
}

pub struct HotkeyAgent {
    tx: Sender<AgentCommand>,
    paused: Arc<AtomicBool>,
    runtime: Runtime,
}

impl HotkeyAgent {
    pub fn start(app: AppHandle) -> Result<Self, String> {
        let map: Arc<Mutex<HashMap<u32, TriggerTarget>>> = Arc::new(Mutex::new(HashMap::new()));
        let listener_map = map.clone();
        let paused = Arc::new(AtomicBool::new(false));
        let listener_paused = paused.clone();
        let runtime = Runtime::new();
        let listener_runtime = runtime.clone();

        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            while let Ok(event) = receiver.recv() {
                if !matches!(event.state, HotKeyState::Pressed) {
                    continue;
                }
                if listener_paused.load(Ordering::SeqCst) {
                    continue;
                }

                let Some(target) = listener_map.lock().get(&event.id).cloned() else {
                    continue;
                };

                if target.is_rotation() {
                    let mut last_fire = listener_runtime.last_fire.lock();
                    let now = Instant::now();
                    if should_throttle(last_fire.get(&event.id).copied(), now) {
                        continue;
                    }
                    last_fire.insert(event.id, now);
                }

                match target {
                    TriggerTarget::Script { script_id, .. } => {
                        run_script(&app, &script_id, &listener_runtime)
                    }
                    TriggerTarget::Control { control_id, .. } => {
                        run_control(&app, &control_id, &listener_runtime)
                    }
                }
            }
        });

        let (tx, rx) = mpsc::channel::<AgentCommand>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
        let manager_map = map.clone();

        std::thread::spawn(move || {
            let manager = match GlobalHotKeyManager::new() {
                Ok(manager) => {
                    let _ = ready_tx.send(Ok(()));
                    manager
                }
                Err(error) => {
                    let _ = ready_tx.send(Err(error.to_string()));
                    return;
                }
            };

            let mut hotkeys: Vec<HotKey> = Vec::new();

            loop {
                unsafe {
                    let mut message = MSG::default();
                    while PeekMessageW(
                        &mut message,
                        HWND(std::ptr::null_mut()),
                        0,
                        0,
                        PM_REMOVE,
                    )
                    .as_bool()
                    {
                        let _ = TranslateMessage(&message);
                        DispatchMessageW(&message);
                    }
                }

                let command = match rx.recv_timeout(Duration::from_millis(15)) {
                    Ok(command) => command,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => break,
                };

                match command {
                    AgentCommand::Reload { config, reply } => {
                        for hotkey in hotkeys.drain(..) {
                            let _ = manager.unregister(hotkey);
                        }
                        manager_map.lock().clear();

                        let mut warnings = Vec::new();
                        for binding in agent_bindings(&config) {
                            let trigger = binding.trigger.clone();
                            match parse_hotkey(&trigger) {
                                Ok((modifiers, code)) => {
                                    let hotkey = HotKey::new(Some(modifiers), code);
                                    match manager.register(hotkey) {
                                        Ok(()) => {
                                            let target = match binding.target {
                                                AgentTarget::Script { script_id } => {
                                                    TriggerTarget::Script {
                                                        script_id,
                                                        is_rotation: binding.is_rotation,
                                                    }
                                                }
                                                AgentTarget::Control { control_id } => {
                                                    TriggerTarget::Control { control_id }
                                                }
                                            };
                                            manager_map.lock().insert(hotkey.id(), target);
                                            hotkeys.push(hotkey);
                                        }
                                        Err(error) => warnings.push(format!(
                                            "{trigger}: Windows не дал зарегистрировать горячую клавишу ({error})"
                                        )),
                                    }
                                }
                                Err(error) => warnings.push(format!("{trigger}: {error}")),
                            }
                        }
                        let _ = reply.send(warnings);
                    }
                    AgentCommand::Stop => {
                        for hotkey in hotkeys.drain(..) {
                            let _ = manager.unregister(hotkey);
                        }
                        manager_map.lock().clear();
                        break;
                    }
                }
            }
        });

        match ready_rx.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(())) => Ok(Self {
                tx,
                paused,
                runtime,
            }),
            Ok(Err(error)) => Err(error),
            Err(error) => Err(format!("агент не запустился: {error}")),
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }

    pub fn stop_all(&self) {
        for token in self.runtime.running.lock().values() {
            token.store(true, Ordering::SeqCst);
        }
    }

    pub fn reload(&self, config: &Config) -> Vec<String> {
        let (reply, response) = mpsc::channel();
        if self
            .tx
            .send(AgentCommand::Reload {
                config: Box::new(config.clone()),
                reply,
            })
            .is_err()
        {
            return vec!["агент не запущен".to_string()];
        }

        response
            .recv_timeout(Duration::from_secs(2))
            .unwrap_or_else(|_| vec!["агент не ответил за 2 секунды".to_string()])
    }
}

fn parse_hotkey(trigger: &str) -> Result<(Modifiers, Code), String> {
    let parts: Vec<&str> = trigger
        .split('-')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 2 {
        return Err("триггер должен содержать модификаторы и клавишу".into());
    }

    let key = *parts.last().unwrap();
    let mut modifiers = Modifiers::empty();
    for modifier in &parts[..parts.len() - 1] {
        match modifier.to_ascii_lowercase().as_str() {
            "ctrl" | "rctrl" => modifiers |= Modifiers::CONTROL,
            "alt" | "ralt" | "opt" | "ropt" => modifiers |= Modifiers::ALT,
            "shift" | "rshift" => modifiers |= Modifiers::SHIFT,
            "win" | "rwin" | "cmd" | "rcmd" => modifiers |= Modifiers::SUPER,
            other => return Err(format!("неизвестный модификатор {other}")),
        }
    }

    let code = match key {
        "f13" => Code::F13,
        "f14" => Code::F14,
        "f15" => Code::F15,
        "f16" => Code::F16,
        "f17" => Code::F17,
        "f18" => Code::F18,
        "f19" => Code::F19,
        "f20" => Code::F20,
        "f21" => Code::F21,
        "f22" => Code::F22,
        "f23" => Code::F23,
        "f24" => Code::F24,
        other => return Err(format!("неизвестная триггер-клавиша {other}")),
    };

    Ok((modifiers, code))
}

fn run_control(app: &AppHandle, control_id: &str, runtime: &Runtime) {
    let binding = {
        let state = app.state::<AppState>();
        let loaded = state.loaded.lock();
        let layers = &loaded.applied.layers;
        if layers.is_empty() {
            return;
        }
        let index = state
            .active_layer
            .load(Ordering::SeqCst)
            .min(layers.len() - 1);
        let Some(layer) = layers.get(index) else {
            return;
        };
        let Some(control) = layer
            .controls
            .iter()
            .find(|control| control.id == control_id)
        else {
            return;
        };
        control.binding.clone()
    };

    match binding {
        Binding::Native { action } => {
            let app = app.clone();
            std::thread::spawn(move || {
                if let Err(error) = execute_native_action(&action) {
                    let _ = app.emit("script-error", format!("Действие не выполнено: {error}"));
                }
            });
        }
        Binding::Script { script_id, .. } => run_script(app, &script_id, runtime),
        Binding::LayerSwitch { action } => {
            let target = {
                let state = app.state::<AppState>();
                let loaded = state.loaded.lock();
                let layers = &loaded.applied.layers;
                let current = state.active_layer.load(Ordering::SeqCst);
                resolve_layer_switch(current, layers, &action)
            };
            match target {
                Some(index) => {
                    if let Err(error) = layers::activate(app, index) {
                        let _ = app.emit(
                            "script-error",
                            format!("Не удалось переключить слой: {error}"),
                        );
                    }
                }
                None => {
                    let _ = app.emit("script-error", "Слой для переключения не найден".to_string());
                }
            }
        }
    }
}

fn run_script(app: &AppHandle, script_id: &str, runtime: &Runtime) {
    let (script, policy) = {
        let state = app.state::<AppState>();
        let loaded = state.loaded.lock();
        let Some(script) = loaded
            .applied
            .scripts
            .iter()
            .find(|script| script.id == script_id)
            .cloned()
        else {
            let _ = app.emit("script-error", format!("Сценарий {script_id} не найден"));
            return;
        };
        let policy = match script.concurrency {
            Concurrency::Inherit => loaded.applied.settings.script_concurrency,
            other => other,
        };
        (script, policy)
    };

    let token = {
        let mut running = runtime.running.lock();
        let is_running = running.contains_key(&script.id);
        match concurrency_decision(policy, is_running) {
            StartDecision::Ignore => return,
            StartDecision::Restart => {
                if let Some(previous) = running.get(&script.id) {
                    previous.store(true, Ordering::SeqCst);
                }
            }
            StartDecision::Start => {}
        }

        let token = Arc::new(AtomicBool::new(false));
        running.insert(script.id.clone(), token.clone());
        token
    };

    let app = app.clone();
    let runtime = runtime.clone();
    std::thread::spawn(move || {
        let runner = Runner::new(
            Box::new(TauriExecutor::new(app.clone())),
            Box::new(StdSleeper),
            token.clone(),
        );
        if let Err(error) = runner.run(&script) {
            let _ = app.emit(
                "script-error",
                format!("Сценарий «{}»: {error}", script.name),
            );
        }

        let mut running = runtime.running.lock();
        let still_current = running
            .get(&script.id)
            .map(|current| Arc::ptr_eq(current, &token))
            .unwrap_or(false);
        if still_current {
            running.remove(&script.id);
        }
    });
}
