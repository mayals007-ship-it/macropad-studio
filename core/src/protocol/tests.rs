use crate::config::{Chord, LedConfig, MouseAction, NativeAction};

use super::*;

fn prefix(p: &Packet, n: usize) -> &[u8] {
    &p[..n]
}

#[test]
fn ctrl_c_binding_matches_reference() {
    let a = NativeAction::Key {
        key: "c".into(),
        modifiers: vec!["ctrl".into()],
    };
    let p = encode_binding(1, 1, &a).unwrap();
    assert_eq!(
        prefix(&p[0], 13),
        &[0x03, 0xfe, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0x01, 0x06]
    );
}

#[test]
fn media_volume_up_matches_reference() {
    let a = NativeAction::Media {
        key: "volumeup".into(),
    };
    let p = encode_binding(1, 1, &a).unwrap();
    assert_eq!(
        prefix(&p[0], 13),
        &[0x03, 0xfe, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0xe9, 0x00]
    );
}

#[test]
fn empty_action_is_zero_pair() {
    let p = encode_binding(1, 1, &NativeAction::None).unwrap();
    assert_eq!(
        prefix(&p[0], 13),
        &[0x03, 0xfe, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0]
    );
}

#[test]
fn led_backlight_cyan_matches_reference() {
    let p = encode_led(
        1,
        &LedConfig {
            mode: "backlight".into(),
            color: "cyan".into(),
        },
    )
    .unwrap();
    assert_eq!(
        prefix(&p[0], 13),
        &[0x03, 0xfe, 0xb0, 1, 8, 0, 0, 0, 0, 0, 1, 0, 0x51]
    );
    assert_eq!(prefix(&p[1], 4), &[0x03, 0xfd, 0xfe, 0xff]);
}

#[test]
fn led_backlight_white_uses_mode_five() {
    let p = encode_led(
        1,
        &LedConfig {
            mode: "backlight".into(),
            color: "white".into(),
        },
    )
    .unwrap();
    assert_eq!(
        prefix(&p[0], 13),
        &[0x03, 0xfe, 0xb0, 1, 8, 0, 0, 0, 0, 0, 1, 0, 0x05]
    );
}

#[test]
fn sequence_with_delay_emits_delay_record() {
    let a = NativeAction::Sequence {
        chords: vec![Chord {
            key: "h".into(),
            modifiers: vec![],
        }],
        delay_ms: 1000,
    };
    let p = encode_binding(1, 1, &a).unwrap();
    assert_eq!(prefix(&p[1], 7), &[0x03, 0xfe, 1, 1, 5, 0xe8, 0x03]);
}

#[test]
fn knob_ids_are_16_17_18() {
    assert_eq!(key_id("knob-ccw").unwrap(), 16);
    assert_eq!(key_id("knob-press").unwrap(), 17);
    assert_eq!(key_id("knob-cw").unwrap(), 18);
}

#[test]
fn f13_and_aliases_resolve() {
    assert_eq!(parse_key("f13").unwrap(), 0x68);
    assert_eq!(parse_key("del").unwrap(), 0x4c);
    assert_eq!(parse_key("esc").unwrap(), 0x29);
}

#[test]
fn unknown_key_is_an_error() {
    assert!(parse_key("definitely-not-a-key").is_err());
}

#[test]
fn sequence_over_18_is_rejected() {
    let a = NativeAction::Sequence {
        chords: (0..19)
            .map(|_| Chord {
                key: "a".into(),
                modifiers: vec![],
            })
            .collect(),
        delay_ms: 0,
    };
    assert!(encode_binding(1, 1, &a).is_err());
}

#[test]
fn ctrl_wheel_encodes_mouse_modifier() {
    let a = NativeAction::Mouse {
        action: MouseAction::Wheel {
            delta: 1,
            modifiers: vec!["ctrl".into()],
        },
    };
    let p = encode_binding(16, 1, &a).unwrap();
    assert_eq!(
        prefix(&p[0], 16),
        &[0x03, 0xfe, 16, 1, 3, 0, 0, 0, 0, 0, 3, 0x01, 0, 0, 0, 1]
    );
}

#[test]
fn key_and_media_names_are_readable() {
    assert_eq!(key_name(0x04), Some("a"));
    assert_eq!(key_name(0x68), Some("f13"));
    assert_eq!(media_name(0xe9), Some("volumeup"));
}

#[test]
fn dangerous_commands_are_forbidden() {
    assert!(is_forbidden(0xef));
    assert!(is_forbidden(0xfc));
    assert!(!is_forbidden(0xfe));
}
