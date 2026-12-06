use crate::config::{Binding, Config, NativeAction};
use crate::protocol::{
    encode_binding, encode_led, finish_binding, identify_packet, key_id, parse_identify, parse_record,
    read_layer_packet, DeviceLayout, Packet, ProtocolError, ReadKind, ReadRecord,
};
use crate::usb::{write_all_checked, DeviceWriter, UsbError};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteStats {
    pub bindings: usize,
    pub packets: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeviceSnapshot {
    pub layout: DeviceLayout,
    pub layers: Vec<ReadLayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadLayer {
    pub index: u8,
    pub records: Vec<ReadRecord>,
}

pub fn build_packets(config: &Config) -> Result<Vec<Packet>, ProtocolError> {
    let mut packets = Vec::new();

    for (index, layer) in config.layers.iter().enumerate() {
        let layer_number = (index + 1) as u8;

        for control in &layer.controls {
            let id = key_id(&control.id)?;
            let action = match &control.binding {
                Binding::Native { action } => action.clone(),
                Binding::Script { trigger, .. } => {
                    let trigger = trigger.as_deref().ok_or_else(|| {
                        ProtocolError::Invalid(
                            "триггер не назначен: запишите конфигурацию ещё раз".into(),
                        )
                    })?;
                    trigger_action(trigger)?
                }
            };

            packets.extend(encode_binding(id, layer_number, &action)?);
            packets.extend(finish_binding());
        }

        packets.extend(encode_led(layer_number, &layer.led)?);
    }

    Ok(packets)
}

pub fn write_config(
    writer: &mut dyn DeviceWriter,
    config: &Config,
) -> Result<WriteStats, UsbError> {
    let packets = build_packets(config)?;
    let bindings = config
        .layers
        .iter()
        .map(|layer| layer.controls.len())
        .sum();
    let packet_count = packets.len();
    write_all_checked(writer, &packets)?;
    Ok(WriteStats {
        bindings,
        packets: packet_count,
    })
}

pub fn read_snapshot(
    writer: &mut dyn DeviceWriter,
    keys: u8,
    knobs: u8,
) -> Result<Option<DeviceSnapshot>, UsbError> {
    write_all_checked(writer, &[identify_packet()])?;
    let layout = match writer.read_timeout(700)? {
        Some(reply) => match parse_identify(&reply) {
            Some(layout) => layout,
            None => return Ok(None),
        },
        None => return Ok(None),
    };

    let keys = if layout.keys > 0 { layout.keys } else { keys };
    let knobs = if layout.knobs > 0 { layout.knobs } else { knobs };

    let mut packets = Vec::new();
    for layer in 1..=3u8 {
        write_all_checked(writer, &[read_layer_packet(keys, knobs, layer)])?;
        while let Some(reply) = writer.read_timeout(300)? {
            let mut packet = [0u8; 64];
            let len = reply.len().min(packet.len());
            packet[..len].copy_from_slice(&reply[..len]);
            packets.push(packet);
        }
    }

    Ok(parse_snapshot(&packets, keys, knobs))
}

pub fn parse_snapshot(packets: &[Packet], keys: u8, knobs: u8) -> Option<DeviceSnapshot> {
    let mut layers = vec![
        ReadLayer {
            index: 1,
            records: Vec::new(),
        },
        ReadLayer {
            index: 2,
            records: Vec::new(),
        },
        ReadLayer {
            index: 3,
            records: Vec::new(),
        },
    ];
    let mut found = false;

    for packet in packets {
        let Some(record) = parse_record(packet) else {
            continue;
        };
        if !(1..=3).contains(&record.layer) {
            continue;
        }
        found = true;
        layers[(record.layer - 1) as usize].records.push(record);
    }

    if !found {
        return None;
    }

    for layer in &mut layers {
        layer.records.sort_by_key(|record| record.slot);
    }

    Some(DeviceSnapshot {
        layout: DeviceLayout { keys, knobs },
        layers,
    })
}

pub fn verify_snapshot(config: &Config, snapshot: &DeviceSnapshot) -> bool {
    for (layer_index, layer) in config.layers.iter().enumerate() {
        let Some(read_layer) = snapshot.layers.get(layer_index) else {
            return false;
        };

        for control in &layer.controls {
            let Ok(slot) = key_id(&control.id) else {
                return false;
            };
            let action = match &control.binding {
                Binding::Native { action } => action.clone(),
                Binding::Script { trigger, .. } => {
                    let Some(trigger) = trigger.as_deref() else {
                        return false;
                    };
                    let Ok(action) = trigger_action(trigger) else {
                        return false;
                    };
                    action
                }
            };
            let Ok(packets) = encode_binding(slot, (layer_index + 1) as u8, &action) else {
                return false;
            };
            let Some(expected) = packets.first() else {
                return false;
            };
            let Some(record) = read_layer
                .records
                .iter()
                .find(|record| record.slot == slot && !matches!(record.kind, ReadKind::Delay(_) | ReadKind::Led(_)))
            else {
                return false;
            };
            if record.raw.len() < expected.len() || record.raw[2..] != expected[2..] {
                return false;
            }
        }
    }

    true
}

pub fn trigger_action(trigger: &str) -> Result<NativeAction, ProtocolError> {
    let parts: Vec<&str> = trigger.split('-').filter(|part| !part.is_empty()).collect();
    if parts.len() < 2 {
        return Err(ProtocolError::Invalid(format!(
            "триггер {trigger} должен содержать модификатор и клавишу"
        )));
    }
    let key = parts.last().unwrap().to_string();
    let modifiers = parts[..parts.len() - 1]
        .iter()
        .map(|part| (*part).to_string())
        .collect();
    Ok(NativeAction::Key { key, modifiers })
}

#[cfg(test)]
mod tests;

