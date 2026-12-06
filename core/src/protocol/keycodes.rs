use super::error::ProtocolError;

pub fn parse_key(name: &str) -> Result<u8, ProtocolError> {
    let name = name.trim().to_ascii_lowercase();
    if name.is_empty() {
        return Err(ProtocolError::UnknownKey(name));
    }

    if name.starts_with('<') && name.ends_with('>') {
        let inner = &name[1..name.len() - 1];
        return inner
            .parse::<u8>()
            .map_err(|_| ProtocolError::UnknownKey(name.clone()));
    }

    if name.len() == 1 {
        let byte = name.as_bytes()[0];
        if byte.is_ascii_lowercase() {
            return Ok(0x04 + (byte - b'a'));
        }
        if byte.is_ascii_digit() {
            return Ok(match byte {
                b'1'..=b'9' => 0x1e + (byte - b'1'),
                b'0' => 0x27,
                _ => unreachable!(),
            });
        }
    }

    if let Some(rest) = name.strip_prefix('f') {
        if let Ok(number) = rest.parse::<u8>() {
            return match number {
                1..=12 => Ok(0x3a + (number - 1)),
                13..=24 => Ok(0x68 + (number - 13)),
                _ => Err(ProtocolError::UnknownKey(name)),
            };
        }
    }

    let code = match name.as_str() {
        "enter" | "return" => 0x28,
        "escape" | "esc" => 0x29,
        "backspace" => 0x2a,
        "tab" => 0x2b,
        "space" | "spacebar" => 0x2c,
        "minus" => 0x2d,
        "equal" => 0x2e,
        "leftbracket" => 0x2f,
        "rightbracket" => 0x30,
        "backslash" => 0x31,
        "nonushash" => 0x32,
        "semicolon" => 0x33,
        "quote" => 0x34,
        "grave" => 0x35,
        "comma" => 0x36,
        "dot" | "period" => 0x37,
        "slash" => 0x38,
        "capslock" | "caps" => 0x39,
        "printscreen" => 0x46,
        "scrolllock" => 0x47,
        "pause" => 0x48,
        "insert" | "ins" => 0x49,
        "home" => 0x4a,
        "pageup" | "pgup" => 0x4b,
        "delete" | "del" => 0x4c,
        "end" => 0x4d,
        "pagedown" | "pgdn" => 0x4e,
        "right" => 0x4f,
        "left" => 0x50,
        "down" => 0x51,
        "up" => 0x52,
        "numlock" => 0x53,
        "numpadslash" => 0x54,
        "numpadasterisk" => 0x55,
        "numpadminus" => 0x56,
        "numpadplus" => 0x57,
        "numpadenter" => 0x58,
        "numpad1" => 0x59,
        "numpad2" => 0x5a,
        "numpad3" => 0x5b,
        "numpad4" => 0x5c,
        "numpad5" => 0x5d,
        "numpad6" => 0x5e,
        "numpad7" => 0x5f,
        "numpad8" => 0x60,
        "numpad9" => 0x61,
        "numpad0" => 0x62,
        "numpaddot" => 0x63,
        "nonusbackslash" => 0x64,
        "application" | "menu" => 0x65,
        "power" => 0x66,
        "numpadequal" => 0x67,
        _ => return Err(ProtocolError::UnknownKey(name)),
    };
    Ok(code)
}

pub fn modifier_bits(mods: &[String]) -> Result<u8, ProtocolError> {
    let mut bits = 0u8;
    for modifier in mods {
        let bit = match modifier.to_ascii_lowercase().as_str() {
            "ctrl" => 0x01,
            "shift" => 0x02,
            "alt" | "opt" => 0x04,
            "win" | "cmd" => 0x08,
            "rctrl" => 0x10,
            "rshift" => 0x20,
            "ralt" | "ropt" => 0x40,
            "rwin" | "rcmd" => 0x80,
            other => return Err(ProtocolError::UnknownModifier(other.to_string())),
        };
        bits |= bit;
    }
    Ok(bits)
}

pub fn mouse_modifier_bits(mods: &[String]) -> Result<u8, ProtocolError> {
    let mut bits = 0u8;
    for modifier in mods {
        let bit = match modifier.to_ascii_lowercase().as_str() {
            "ctrl" => 0x01,
            "shift" => 0x02,
            "alt" | "opt" => 0x04,
            other => {
                return Err(ProtocolError::Invalid(format!(
                    "мышь поддерживает только ctrl/shift/alt, а не {other}"
                )))
            }
        };
        bits |= bit;
    }
    Ok(bits)
}

pub fn media_usage(name: &str) -> Option<u16> {
    Some(match name.to_ascii_lowercase().as_str() {
        "play" => 0xcd,
        "mute" => 0xe2,
        "volumeup" => 0xe9,
        "volumedown" => 0xea,
        "next" => 0xb5,
        "prev" | "previous" => 0xb6,
        "stop" => 0xb7,
        "brightnessup" | "screenbrightnessup" => 0x6f,
        "brightnessdown" | "screenbrightnessdown" => 0x70,
        "calculator" => 0x192,
        "screenlock" => 0x19e,
        "favorites" => 0x182,
        "webpagehome" => 0x223,
        "webpageback" => 0x224,
        "webpageforward" => 0x225,
        _ => return None,
    })
}

pub fn key_name(code: u8) -> Option<&'static str> {
    const LETTERS: [&str; 26] = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
        "r", "s", "t", "u", "v", "w", "x", "y", "z",
    ];
    const DIGITS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
    const F1_TO_F12: [&str; 12] = [
        "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12",
    ];
    const F13_TO_F24: [&str; 12] = [
        "f13", "f14", "f15", "f16", "f17", "f18", "f19", "f20", "f21", "f22", "f23", "f24",
    ];

    if (0x04..=0x1d).contains(&code) {
        return Some(LETTERS[(code - 0x04) as usize]);
    }
    if (0x1e..=0x27).contains(&code) {
        return Some(DIGITS[(code - 0x1e) as usize]);
    }
    if (0x3a..=0x45).contains(&code) {
        return Some(F1_TO_F12[(code - 0x3a) as usize]);
    }
    if (0x68..=0x73).contains(&code) {
        return Some(F13_TO_F24[(code - 0x68) as usize]);
    }

    Some(match code {
        0x28 => "enter",
        0x29 => "esc",
        0x2a => "backspace",
        0x2b => "tab",
        0x2c => "space",
        0x2d => "minus",
        0x2e => "equal",
        0x2f => "leftbracket",
        0x30 => "rightbracket",
        0x31 => "backslash",
        0x32 => "nonushash",
        0x33 => "semicolon",
        0x34 => "quote",
        0x35 => "grave",
        0x36 => "comma",
        0x37 => "dot",
        0x38 => "slash",
        0x39 => "capslock",
        0x46 => "printscreen",
        0x47 => "scrolllock",
        0x48 => "pause",
        0x49 => "insert",
        0x4a => "home",
        0x4b => "pageup",
        0x4c => "delete",
        0x4d => "end",
        0x4e => "pagedown",
        0x4f => "right",
        0x50 => "left",
        0x51 => "down",
        0x52 => "up",
        0x53 => "numlock",
        0x54 => "numpadslash",
        0x55 => "numpadasterisk",
        0x56 => "numpadminus",
        0x57 => "numpadplus",
        0x58 => "numpadenter",
        0x59 => "numpad1",
        0x5a => "numpad2",
        0x5b => "numpad3",
        0x5c => "numpad4",
        0x5d => "numpad5",
        0x5e => "numpad6",
        0x5f => "numpad7",
        0x60 => "numpad8",
        0x61 => "numpad9",
        0x62 => "numpad0",
        0x63 => "numpaddot",
        0x64 => "nonusbackslash",
        0x65 => "application",
        0x66 => "power",
        0x67 => "numpadequal",
        _ => return None,
    })
}

pub fn media_name(usage: u16) -> Option<&'static str> {
    Some(match usage {
        0xcd => "play",
        0xe2 => "mute",
        0xe9 => "volumeup",
        0xea => "volumedown",
        0xb5 => "next",
        0xb6 => "prev",
        0xb7 => "stop",
        0x6f => "brightnessup",
        0x70 => "brightnessdown",
        0x192 => "calculator",
        0x19e => "screenlock",
        0x182 => "favorites",
        0x223 => "webpagehome",
        0x224 => "webpageback",
        0x225 => "webpageforward",
        _ => return None,
    })
}
