use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use parking_lot::Mutex;
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
};

use macropad_core::config::Config;
use macropad_core::script::{Runner, StdSleeper};
use macropad_core::trigger::trigger_bindings;

use crate::executor::TauriExecutor;
use crate::state::AppState;

enum AgentCommand {
    Reload {
        config: Config,
        reply: Sender<Vec<String>>,
    },
    #[allow(dead_code)]
    Stop,
}

pub struct HotkeyAgent {
    tx: Sender<AgentCommand>,
    paused: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

impl HotkeyAgent {
    pub fn start(app: AppHandle) -> Result<Self, String> {
        let map: Arc<Mutex<HashMap<u32, String>>> = Arc::new(Mutex::new(HashMap::new()));
        let listener_map = map.clone();
        let paused = Arc::new(AtomicBool::new(false));
        let listener_paused = paused.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let listener_cancel = cancel.clone();

        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            while let Ok(event) = receiver.recv() {
                if !matches!(event.state, HotKeyState::Pressed) {
                    continue;
                }
                if listener_paused.load(std::sync::atomic::Ordering::SeqCst) {
                    continue;
                }
                let script_id = listener_map.lock().get(&event.id).cloned();
                if let Some(script_id) = script_id {
                    run_script(&app, &script_id, listener_cancel.clone());
                }
            }
        });

        let (tx, rx) = mpsc::channel::<AgentCommand>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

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
                        map.lock().clear();

                        let mut warnings = Vec::new();
                        for (trigger, script_id) in trigger_bindings(&config) {
                            match parse_hotkey(&trigger) {
                                Ok((modifiers, code)) => {
                                    let hotkey = HotKey::new(Some(modifiers), code);
                                    match manager.register(hotkey) {
                                        Ok(()) => {
                                            map.lock().insert(hotkey.id(), script_id);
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
                        map.lock().clear();
                        break;
                    }
                }
            }
        });

        match ready_rx.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(())) => Ok(Self { tx, paused, cancel }),
            Ok(Err(error)) => Err(error),
            Err(error) => Err(format!("агент не запустился: {error}")),
        }
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused
            .store(paused, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn stop_all(&self) {
        self.cancel
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn reload(&self, config: &Config) -> Vec<String> {
        let (reply, response) = mpsc::channel();
        if self
            .tx
            .send(AgentCommand::Reload {
                config: config.clone(),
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

fn run_script(app: &AppHandle, script_id: &str, cancel: Arc<AtomicBool>) {
    let state = app.state::<AppState>();
    let script = state
        .loaded
        .lock()
        .applied
        .scripts
        .iter()
        .find(|script| script.id == script_id)
        .cloned();

    let Some(script) = script else {
        eprintln!("agent: script {script_id} not found");
        return;
    };

    cancel.store(false, std::sync::atomic::Ordering::SeqCst);
    let app = app.clone();
    std::thread::spawn(move || {
        let runner = Runner::new(
            Box::new(TauriExecutor::new(app)),
            Box::new(StdSleeper),
            cancel,
        );
        if let Err(error) = runner.run(&script) {
            eprintln!("agent: script {} failed: {error}", script.id);
        }
    });
}
