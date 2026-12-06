use crate::config::{LedConfig, MouseAction, NativeAction};
use serde::Serialize;

use super::error::ProtocolError;
use super::keycodes::{media_usage, modifier_bits, mouse_modifier_bits, parse_key};

/// One 64-byte protocol message. Byte 0 is the HID report id (0x03);
/// the remaining bytes are the payload. When handed to hidapi, the report
/// id is sent first and the 64-byte report is padded with one trailing zero.
pub type Packet = [u8; 64];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DeviceLayout {
    pub keys: u8,
    pub knobs: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ReadKind {
    Keyboard { count: u8, pairs: Vec<(u8, u8)> },
    Media(u16),
    Mouse { action: u8, bytes: Vec<u8> },
    Delay(u16),
    Led(u8),
    Unknown(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadRecord {
    pub slot: u8,
    pub layer: u8,
    pub kind: ReadKind,
    pub raw: Vec<u8>,
}

pub fn key_id(control_id: &str) -> Result<u8, ProtocolError> {
    match control_id {
        "btn-1" => Ok(1),
        "btn-2" => Ok(2),
        "btn-3" => Ok(3),
        "btn-4" => Ok(4),
        "btn-5" => Ok(5),
        "btn-6" => Ok(6),
        "knob-ccw" => Ok(16),
        "knob-press" => Ok(17),
        "knob-cw" => Ok(18),
        other => Err(ProtocolError::UnknownControl(other.to_string())),
    }
}

pub fn encode_binding(
    key_id: u8,
    layer: u8,
    action: &NativeAction,
) -> Result<Vec<Packet>, ProtocolError> {
    validate_layer(layer)?;
    if key_id == 0 || key_id > 18 {
        return Err(ProtocolError::Invalid(format!("id клавиши {key_id}")));
    }

    let mut packets = Vec::new();

    match action {
        NativeAction::Key { key, modifiers } => {
            let mods = modifier_bits(modifiers)?;
            let code = parse_key(key)?;
            packets.push(packet(&[
                0x03, 0xfe, key_id, layer, 0x01, 0, 0, 0, 0, 0, 0x01, mods, code,
            ]));
        }
        NativeAction::Sequence { chords, delay_ms } => {
            if chords.is_empty() {
                return Err(ProtocolError::EmptySequence);
            }
            if chords.len() > 18 {
                return Err(ProtocolError::SequenceTooLong(chords.len()));
            }
            if *delay_ms > 6000 {
                return Err(ProtocolError::InvalidDelay(*delay_ms));
            }

            let mut payload = vec![
                0x03,
                0xfe,
                key_id,
                layer,
                0x01,
                0,
                0,
                0,
                0,
                0,
                chords.len() as u8,
            ];
            for chord in chords {
                payload.push(modifier_bits(&chord.modifiers)?);
                payload.push(parse_key(&chord.key)?);
            }
            packets.push(packet(&payload));

            if *delay_ms > 0 {
                let [lo, hi] = delay_ms.to_le_bytes();
                packets.push(packet(&[0x03, 0xfe, key_id, layer, 0x05, lo, hi]));
            }
        }
        NativeAction::Media { key } => {
            let usage = media_usage(key)
                .ok_or_else(|| ProtocolError::UnknownMedia(key.to_string()))?;
            let [lo, hi] = usage.to_le_bytes();
            packets.push(packet(&[
                0x03, 0xfe, key_id, layer, 0x02, 0, 0, 0, 0, 0, 0, lo, hi,
            ]));
        }
        NativeAction::Mouse { action } => match action {
            MouseAction::Click {
                button,
                double: _,
                modifiers,
            } => {
                let mods = mouse_modifier_bits(modifiers)?;
                let buttons = mouse_buttons(button)?;
                packets.push(packet(&[
                    0x03, 0xfe, key_id, layer, 0x03, 0, 0, 0, 0, 0, 0x01, mods, buttons,
                ]));
            }
            MouseAction::Wheel { delta, modifiers } => {
                let mods = mouse_modifier_bits(modifiers)?;
                packets.push(packet(&[
                    0x03,
                    0xfe,
                    key_id,
                    layer,
                    0x03,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0x03,
                    mods,
                    0,
                    0,
                    0,
                    *delta as u8,
                ]));
            }
            MouseAction::Move {
                dx,
                dy,
                modifiers,
            } => {
                let mods = mouse_modifier_bits(modifiers)?;
                packets.push(packet(&[
                    0x03,
                    0xfe,
                    key_id,
                    layer,
                    0x03,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0x05,
                    mods,
                    0,
                    *dx as u8,
                    *dy as u8,
                ]));
            }
        },
        NativeAction::None => {
            packets.push(packet(&[
                0x03, 0xfe, key_id, layer, 0x01, 0, 0, 0, 0, 0, 0x01, 0, 0,
            ]));
        }
    }

    Ok(packets)
}

pub fn encode_led(layer: u8, led: &LedConfig) -> Result<Vec<Packet>, ProtocolError> {
    validate_layer(layer)?;
    let code = led_code(&led.mode, &led.color)?;
    Ok(vec![
        packet(&[
            0x03, 0xfe, 0xb0, layer, 0x08, 0, 0, 0, 0, 0, 0x01, 0x00, code,
        ]),
        packet(&[0x03, 0xfd, 0xfe, 0xff]),
    ])
}

pub fn finish_binding() -> Vec<Packet> {
    vec![
        packet(&[0x03, 0xaa, 0xaa]),
        packet(&[0x03, 0xfd, 0xfe, 0xff]),
        packet(&[0x03, 0xaa, 0xaa]),
    ]
}

pub fn identify_packet() -> Packet {
    packet(&[0x03, 0xfb, 0xfb, 0xfb])
}

pub fn read_layer_packet(keys: u8, knobs: u8, layer: u8) -> Packet {
    packet(&[0x03, 0xfa, keys, knobs, layer])
}

pub fn is_forbidden(command: u8) -> bool {
    matches!(command, 0xef | 0xfc)
}

pub fn parse_identify(payload: &[u8]) -> Option<DeviceLayout> {
    if payload.len() < 4 || payload[0] != 0x03 || payload[1] != 0xfb {
        return None;
    }
    Some(DeviceLayout {
        keys: payload[2],
        knobs: payload[3],
    })
}

pub fn parse_record(payload: &[u8]) -> Option<ReadRecord> {
    if payload.len() < 13 {
        return None;
    }
    if payload[0] != 0x03 {
        return None;
    }
    if payload[1] != 0xfa && payload[1] != 0xfe {
        return None;
    }

    let slot = payload[2];
    let layer = payload[3];
    let kind_byte = payload[4];
    let kind = match kind_byte {
        0x01 => {
            let count = payload[10];
            let mut pairs = Vec::with_capacity(count as usize);
            for index in 0..count as usize {
                let offset = 11 + index * 2;
                if offset + 1 >= payload.len() {
                    break;
                }
                pairs.push((payload[offset], payload[offset + 1]));
            }
            ReadKind::Keyboard { count, pairs }
        }
        0x02 => ReadKind::Media(u16::from_le_bytes([payload[11], payload[12]])),
        0x03 => ReadKind::Mouse {
            action: payload[10],
            bytes: payload[10..16.min(payload.len())].to_vec(),
        },
        0x05 => {
            if payload.len() < 7 {
                return None;
            }
            ReadKind::Delay(u16::from_le_bytes([payload[5], payload[6]]))
        }
        0x08 => ReadKind::Led(payload[12]),
        other => ReadKind::Unknown(other),
    };

    Some(ReadRecord {
        slot,
        layer,
        kind,
        raw: payload.to_vec(),
    })
}

fn validate_layer(layer: u8) -> Result<(), ProtocolError> {
    if (1..=3).contains(&layer) {
        Ok(())
    } else {
        Err(ProtocolError::InvalidLayer(layer))
    }
}

fn packet(parts: &[u8]) -> Packet {
    let mut packet = [0u8; 64];
    let len = parts.len().min(packet.len());
    packet[..len].copy_from_slice(&parts[..len]);
    packet
}

fn mouse_buttons(button: &str) -> Result<u8, ProtocolError> {
    let mut bits = 0u8;
    for part in button.split('+') {
        bits |= match part.trim().to_ascii_lowercase().as_str() {
            "left" => 0x01,
            "right" => 0x02,
            "middle" => 0x04,
            other => {
                return Err(ProtocolError::Invalid(format!(
                    "кнопка мыши {other}"
                )))
            }
        };
    }
    if bits == 0 {
        return Err(ProtocolError::Invalid("кнопка мыши не указана".into()));
    }
    Ok(bits)
}

fn led_code(mode: &str, color: &str) -> Result<u8, ProtocolError> {
    let mode = mode.to_ascii_lowercase();
    let color = color.to_ascii_lowercase();

    let (mode_bits, color_bits) = if mode == "white" {
        (5, 0)
    } else if mode == "backlight" && color == "white" {
        (5, 0)
    } else {
        let mode_bits = match mode.as_str() {
            "off" => 0,
            "backlight" => 1,
            "shock" => 2,
            "shock2" => 3,
            "press" => 4,
            other => {
                return Err(ProtocolError::Invalid(format!(
                    "режим подсветки {other}"
                )))
            }
        };
        let color_bits = if color == "white" {
            0
        } else {
            match color.as_str() {
                "red" => 1,
                "orange" => 2,
                "yellow" => 3,
                "green" => 4,
                "cyan" => 5,
                "blue" => 6,
                "purple" => 7,
                other => {
                    return Err(ProtocolError::Invalid(format!(
                        "цвет подсветки {other}"
                    )))
                }
            }
        };
        (mode_bits, color_bits)
    };

    Ok((color_bits << 4) | mode_bits)
}
