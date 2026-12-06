use crate::config::{
    default_config, Binding, Concurrency, Config, Script,
};
use crate::protocol::{encode_binding, key_id, DeviceLayout, Packet, ReadKind, ReadRecord};
use crate::usb::{DeviceWriter, UsbError};

use super::*;

fn record_packet(cmd: u8, slot: u8, layer: u8, kind: u8) -> Packet {
    let mut p = [0u8; 64];
    p[0] = 0x03;
    p[1] = cmd;
    p[2] = slot;
    p[3] = layer;
    p[4] = kind;
    p
}

#[test]
fn build_packets_for_default_config_has_nine_bindings() {
    let packets = build_packets(&default_config()).unwrap();
    // 9 привязок × (запись + 3 коммита) + LED (запись + FD FE FF) = 36 + 2
    assert_eq!(packets.len(), 38);
}

#[test]
fn script_binding_encodes_trigger() {
    let mut config: Config = default_config();
    config.scripts.push(Script {
        id: "s".into(),
        name: "Тест".into(),
        concurrency: Concurrency::Inherit,
        steps: vec![],
    });
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "s".into(),
        trigger: Some("rctrl-ralt-rshift-f13".into()),
    };

    let packets = build_packets(&config).unwrap();
    let found = packets.iter().any(|packet| {
        packet[1] == 0xfe
            && packet[2] == 1
            && packet[4] == 1
            && packet[11] == 0x70
            && packet[12] == 0x68
    });
    assert!(found, "trigger packet not found");
}

#[test]
fn read_parser_handles_out_of_order_layer_three() {
    let p1 = record_packet(0xfa, 3, 3, 1);
    let p2 = record_packet(0xfa, 1, 3, 1);
    let snap = parse_snapshot(&[p1, p2], 6, 1).unwrap();
    let slots: Vec<u8> = snap.layers[2].records.iter().map(|r| r.slot).collect();
    assert_eq!(slots, vec![1, 3]);
}

#[test]
fn garbage_read_returns_none_not_panic() {
    assert!(parse_snapshot(&[[0u8; 64]], 6, 1).is_none());
}

#[test]
fn write_error_is_propagated_once() {
    struct Failing;

    impl DeviceWriter for Failing {
        fn write_packet(&mut self, _: &Packet) -> Result<(), UsbError> {
            Err(UsbError::Disconnected)
        }

        fn read_timeout(&mut self, _: i32) -> Result<Option<Vec<u8>>, UsbError> {
            Ok(None)
        }
    }

    let err = write_config(&mut Failing, &default_config()).unwrap_err();
    assert!(matches!(err, UsbError::Disconnected));
}

fn snapshot_for(config: &Config) -> DeviceSnapshot {
    let mut records = Vec::new();
    for (layer_index, layer) in config.layers.iter().enumerate() {
        for control in &layer.controls {
            let Binding::Native { action } = &control.binding else {
                continue;
            };
            let slot = key_id(&control.id).unwrap();
            let packets = encode_binding(slot, (layer_index + 1) as u8, action).unwrap();
            let mut raw = [0u8; 64];
            raw.copy_from_slice(&packets[0]);
            raw[1] = 0xfa;
            records.push(ReadRecord {
                slot,
                layer: (layer_index + 1) as u8,
                kind: ReadKind::Unknown(1),
                raw: raw.to_vec(),
            });
        }
    }
    DeviceSnapshot {
        layout: DeviceLayout { keys: 6, knobs: 1 },
        layers: vec![ReadLayer {
            index: 1,
            records,
        }],
    }
}

#[test]
fn verification_compares_written_content_not_just_slots() {
    let config = default_config();
    let mut snapshot = snapshot_for(&config);
    assert!(verify_snapshot(&config, &snapshot));

    snapshot.layers[0].records[0].raw[12] ^= 0xff;
    assert!(!verify_snapshot(&config, &snapshot));
}
