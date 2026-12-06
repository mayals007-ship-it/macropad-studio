use std::thread::sleep;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, MOUSE_EVENT_FLAGS, VIRTUAL_KEY,
};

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
    let flags = if down {
        KEYBD_EVENT_FLAGS(0)
    } else {
        KEYEVENTF_KEYUP
    };
    send_inputs(&[keyboard_input(vk, 0, flags)])
}

pub fn send_key(key: &str, modifiers: &[String]) -> Result<(), String> {
    let key_vk = vk_for_key(key).ok_or_else(|| format!("неизвестная клавиша {key}"))?;
    let mods = modifiers
        .iter()
        .map(|modifier| modifier_vk(modifier))
        .collect::<Result<Vec<_>, _>>()?;

    for modifier in &mods {
        send_vk(*modifier, true)?;
    }
    send_vk(key_vk, true)?;
    send_vk(key_vk, false)?;
    for modifier in mods.iter().rev() {
        send_vk(*modifier, false)?;
    }
    Ok(())
}

pub fn type_text(text: &str, interval_ms: u64) -> Result<(), String> {
    for unit in text.encode_utf16() {
        let down = keyboard_input(0, unit, KEYEVENTF_UNICODE);
        let up = keyboard_input(
            0,
            unit,
            KEYBD_EVENT_FLAGS(KEYEVENTF_UNICODE.0 | KEYEVENTF_KEYUP.0),
        );
        send_inputs(&[down, up])?;
        if interval_ms > 0 {
            sleep(Duration::from_millis(interval_ms));
        }
    }
    Ok(())
}

pub fn mouse_click(button: &str, double: bool) -> Result<(), String> {
    let (down, up) = match button {
        "left" => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        "middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        other => return Err(format!("неизвестная кнопка мыши {other}")),
    };

    let clicks = if double { 2 } else { 1 };
    for _ in 0..clicks {
        send_inputs(&[
            mouse_input(down, 0, 0, 0),
            mouse_input(up, 0, 0, 0),
        ])?;
        if double {
            sleep(Duration::from_millis(60));
        }
    }
    Ok(())
}

pub fn mouse_move(dx: i32, dy: i32) -> Result<(), String> {
    send_inputs(&[mouse_input(MOUSEEVENTF_MOVE, dx, dy, 0)])
}

pub fn mouse_scroll(delta: i32) -> Result<(), String> {
    send_inputs(&[mouse_input(
        MOUSEEVENTF_WHEEL,
        0,
        0,
        delta.saturating_mul(120) as u32,
    )])
}

pub fn media_key(name: &str) -> Result<(), String> {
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
    send_vk(vk, true)?;
    send_vk(vk, false)
}
