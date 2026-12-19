use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread::sleep;
use std::time::{Duration, Instant};

use macropad_core::config::MouseAction;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, MOUSE_EVENT_FLAGS,
    VIRTUAL_KEY,
};

static INPUT_LOCK: Mutex<()> = Mutex::new(());
static INPUT_CLOSED: AtomicBool = AtomicBool::new(false);

fn lock_input() -> MutexGuard<'static, ()> {
    INPUT_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn ensure_input_open() -> Result<(), String> {
    if INPUT_CLOSED.load(Ordering::SeqCst) {
        Err("приложение завершается".into())
    } else {
        Ok(())
    }
}

/// Refuse new input injection and wait for an in-flight call to finish.
pub fn begin_shutdown() {
    INPUT_CLOSED.store(true, Ordering::SeqCst);
}

/// Wait until no script is injecting input. Used before process exit so a
/// half-sent chord cannot leave a modifier held down.
pub fn wait_idle(timeout: Duration) -> bool {
    let started = Instant::now();
    loop {
        if INPUT_LOCK.try_lock().is_ok() {
            return true;
        }
        if started.elapsed() >= timeout {
            return false;
        }
        sleep(Duration::from_millis(5));
    }
}

pub fn vk_for_key(name: &str) -> Option<u16> {
    let name = name.trim().to_ascii_lowercase();
    if name.len() == 1 {
        let byte = name.as_bytes()[0];
        if byte.is_ascii_lowercase() {
            return Some(0x41 + (byte - b'a') as u16);
        }
        if byte.is_ascii_digit() {
            return Some(0x30 + (byte - b'0') as u16);
        }
    }

    if let Some(rest) = name.strip_prefix('f') {
        if let Ok(number) = rest.parse::<u16>() {
            if (1..=24).contains(&number) {
                return Some(0x70 + (number - 1));
            }
        }
    }

    Some(match name.as_str() {
        "enter" | "return" | "numpadenter" => 0x0d,
        "escape" | "esc" => 0x1b,
        "backspace" => 0x08,
        "tab" => 0x09,
        "space" | "spacebar" => 0x20,
        "minus" => 0xbd,
        "equal" => 0xbb,
        "leftbracket" => 0xdb,
        "rightbracket" => 0xdd,
        "backslash" => 0xdc,
        "semicolon" => 0xba,
        "quote" => 0xde,
        "grave" => 0xc0,
        "comma" => 0xbc,
        "dot" | "period" => 0xbe,
        "slash" => 0xbf,
        "capslock" => 0x14,
        "printscreen" => 0x2c,
        "scrolllock" => 0x91,
        "pause" => 0x13,
        "insert" | "ins" => 0x2d,
        "home" => 0x24,
        "pageup" | "pgup" => 0x21,
        "delete" | "del" => 0x2e,
        "end" => 0x23,
        "pagedown" | "pgdn" => 0x22,
        "right" => 0x27,
        "left" => 0x25,
        "down" => 0x28,
        "up" => 0x26,
        "numlock" => 0x90,
        "numpadslash" => 0x6f,
        "numpadasterisk" => 0x6a,
        "numpadminus" => 0x6d,
        "numpadplus" => 0x6b,
        "numpad1" => 0x61,
        "numpad2" => 0x62,
        "numpad3" => 0x63,
        "numpad4" => 0x64,
        "numpad5" => 0x65,
        "numpad6" => 0x66,
        "numpad7" => 0x67,
        "numpad8" => 0x68,
        "numpad9" => 0x69,
        "numpad0" => 0x60,
        "numpaddot" => 0x6e,
        "numpadequal" => 0x92,
        "application" | "menu" => 0x5d,
        "power" => 0x5e,
        _ => return None,
    })
}

fn modifier_vk(name: &str) -> Result<u16, String> {
    Ok(match name.to_ascii_lowercase().as_str() {
        "ctrl" => 0x11,
        "shift" => 0x10,
        "alt" | "opt" => 0x12,
        "win" | "cmd" => 0x5b,
        "rctrl" => 0xa3,
        "rshift" => 0xa1,
        "ralt" | "ropt" => 0xa5,
        "rwin" | "rcmd" => 0x5c,
        other => return Err(format!("неизвестный модификатор {other}")),
    })
}

fn keyboard_input(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn mouse_input(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, data: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn send_inputs(inputs: &[INPUT]) -> Result<(), String> {
    let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        return Err("Windows не принял событие ввода".into());
    }
    Ok(())
}

fn send_vk(vk: u16, down: bool) -> Result<(), String> {
    let mut flags = if down {
        KEYBD_EVENT_FLAGS(0)
    } else {
        KEYEVENTF_KEYUP
    };
    if is_extended_vk(vk) {
        flags = KEYBD_EVENT_FLAGS(flags.0 | KEYEVENTF_EXTENDEDKEY.0);
    }
    send_inputs(&[keyboard_input(vk, 0, flags)])
}

/// Keys that live on the extended (E0) part of the PS/2 set and must be sent
/// with KEYEVENTF_EXTENDEDKEY; otherwise arrows can act as NumPad keys.
pub(super) fn is_extended_vk(vk: u16) -> bool {
    matches!(
        vk,
        0x21..=0x28 | 0x2c | 0x2d | 0x2e | 0x5c | 0x5d | 0x6f | 0x90 | 0xa3 | 0xa5
    )
}

pub(super) trait KeySink {
    fn send_key(&mut self, vk: u16, down: bool) -> Result<(), String>;
}

struct WindowsKeySink;

impl KeySink for WindowsKeySink {
    fn send_key(&mut self, vk: u16, down: bool) -> Result<(), String> {
        send_vk(vk, down)
    }
}

/// Tracks keys sent down by the program and releases them in reverse order,
/// including on error paths (`?`) and thread panics.
struct PressedKeys<'a, S: KeySink> {
    sink: &'a mut S,
    pressed: Vec<u16>,
}

impl<'a, S: KeySink> PressedKeys<'a, S> {
    fn new(sink: &'a mut S) -> Self {
        Self {
            sink,
            pressed: Vec::new(),
        }
    }

    fn press(&mut self, vk: u16) -> Result<(), String> {
        self.sink.send_key(vk, true)?;
        self.pressed.push(vk);
        Ok(())
    }

    fn release_all(&mut self) -> Result<(), String> {
        let mut first_error = None;
        let mut failed = Vec::new();

        while let Some(vk) = self.pressed.pop() {
            let mut released = false;
            let mut last_error = None;
            for _ in 0..2 {
                match self.sink.send_key(vk, false) {
                    Ok(()) => {
                        released = true;
                        break;
                    }
                    Err(error) => last_error = Some(error),
                }
            }
            if !released {
                failed.push(vk);
                if first_error.is_none() {
                    first_error = last_error;
                }
            }
        }

        self.pressed = failed;
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl<S: KeySink> Drop for PressedKeys<'_, S> {
    fn drop(&mut self) {
        let _ = self.release_all();
    }
}

pub(super) fn send_key_with<S: KeySink>(
    sink: &mut S,
    key: &str,
    modifiers: &[String],
) -> Result<(), String> {
    let key_vk = vk_for_key(key).ok_or_else(|| format!("неизвестная клавиша {key}"))?;
    let mods = modifiers
        .iter()
        .map(|modifier| modifier_vk(modifier))
        .collect::<Result<Vec<_>, _>>()?;

    let mut keys = PressedKeys::new(sink);
    for modifier in &mods {
        keys.press(*modifier)?;
    }
    keys.press(key_vk)?;
    keys.release_all()
}

pub fn send_key(key: &str, modifiers: &[String]) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;
    let mut sink = WindowsKeySink;
    send_key_with(&mut sink, key, modifiers)
}

pub fn type_text(text: &str, interval_ms: u64) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;

    for unit in text.encode_utf16() {
        ensure_input_open()?;
        let down = keyboard_input(0, unit, KEYEVENTF_UNICODE);
        send_inputs(&[down])?;

        let mut released = false;
        let mut last_error = None;
        for _ in 0..3 {
            let up = keyboard_input(
                0,
                unit,
                KEYBD_EVENT_FLAGS(KEYEVENTF_UNICODE.0 | KEYEVENTF_KEYUP.0),
            );
            match send_inputs(&[up]) {
                Ok(()) => {
                    released = true;
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        if !released {
            return Err(last_error.unwrap_or_else(|| "не удалось отпустить Unicode-клавишу".into()));
        }

        if interval_ms > 0 {
            sleep(Duration::from_millis(interval_ms));
        }
    }
    Ok(())
}

pub fn mouse_click(button: &str, double: bool) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;
    mouse_click_locked(button, double)
}

fn mouse_click_locked(button: &str, double: bool) -> Result<(), String> {
    let (down, up) = match button {
        "left" => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        "middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        other => return Err(format!("неизвестная кнопка мыши {other}")),
    };

    let clicks = if double { 2 } else { 1 };
    for _ in 0..clicks {
        let down_input = mouse_input(down, 0, 0, 0);
        send_inputs(&[down_input])?;

        let mut released = false;
        let mut last_error = None;
        for _ in 0..3 {
            let up_input = mouse_input(up, 0, 0, 0);
            match send_inputs(&[up_input]) {
                Ok(()) => {
                    released = true;
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        if !released {
            return Err(last_error.unwrap_or_else(|| "не удалось отпустить кнопку мыши".into()));
        }

        if double {
            sleep(Duration::from_millis(60));
        }
    }
    Ok(())
}

pub fn mouse_move(dx: i32, dy: i32) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;
    mouse_move_locked(dx, dy)
}

fn mouse_move_locked(dx: i32, dy: i32) -> Result<(), String> {
    send_inputs(&[mouse_input(MOUSEEVENTF_MOVE, dx, dy, 0)])
}

pub fn mouse_scroll(delta: i32) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;
    mouse_scroll_locked(delta)
}

fn mouse_scroll_locked(delta: i32) -> Result<(), String> {
    send_inputs(&[mouse_input(
        MOUSEEVENTF_WHEEL,
        0,
        0,
        delta.saturating_mul(120) as u32,
    )])
}

/// Execute a native mouse action from a virtual layer, holding its modifiers
/// for the duration of the click / scroll / move and releasing them reliably.
pub fn mouse_action(action: &MouseAction) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;
    match action {
        MouseAction::Click {
            button,
            double,
            modifiers,
        } => with_modifiers(modifiers, || mouse_click_locked(button, *double)),
        MouseAction::Wheel { delta, modifiers } => {
            with_modifiers(modifiers, || mouse_scroll_locked(*delta as i32))
        }
        MouseAction::Move { dx, dy, modifiers } => {
            with_modifiers(modifiers, || mouse_move_locked(*dx as i32, *dy as i32))
        }
    }
}

fn with_modifiers<F>(modifiers: &[String], action: F) -> Result<(), String>
where
    F: FnOnce() -> Result<(), String>,
{
    let vks = modifiers
        .iter()
        .map(|modifier| modifier_vk(modifier))
        .collect::<Result<Vec<_>, _>>()?;
    let mut sink = WindowsKeySink;
    let mut keys = PressedKeys::new(&mut sink);
    for vk in &vks {
        keys.press(*vk)?;
    }
    let action_result = action();
    let release_result = keys.release_all();
    action_result.and(release_result)
}

pub fn media_key(name: &str) -> Result<(), String> {
    let _guard = lock_input();
    ensure_input_open()?;

    let vk = match name.to_ascii_lowercase().as_str() {
        "play" => 0xb3,
        "next" => 0xb0,
        "prev" | "previous" => 0xb1,
        "stop" => 0xb2,
        "mute" => 0xad,
        "volumeup" => 0xaf,
        "volumedown" => 0xae,
        other => return Err(format!("неизвестная медиа-клавиша {other}")),
    };

    let mut sink = WindowsKeySink;
    let mut keys = PressedKeys::new(&mut sink);
    keys.press(vk)?;
    keys.release_all()
}
