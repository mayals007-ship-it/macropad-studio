use serde::Serialize;

use macropad_core::config::{Config, ValidationError};
use macropad_core::device::DeviceSnapshot;
use macropad_core::protocol::ReadKind;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceStatusDto {
    pub connected: bool,
    pub vendor_id: String,
    pub product_id: String,
    pub model: String,
    pub layers: u8,
    pub transport: String,
    pub can_read: bool,
    pub error: Option<String>,
}

impl DeviceStatusDto {
    pub fn offline(error: Option<String>) -> Self {
        Self {
            connected: false,
            vendor_id: "1189".into(),
            product_id: "8840".into(),
            model: "6-1".into(),
            layers: 1,
            transport: "hidapi".into(),
            can_read: false,
            error,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStateDto {
    pub draft: Config,
    pub applied: Config,
    pub dirty: bool,
    pub device: DeviceStatusDto,
    pub validation: Vec<ValidationError>,
    pub readback: Option<SnapshotDto>,
    pub backup_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteReportDto {
    pub bindings: usize,
    pub packets: usize,
    pub verified: Option<bool>,
    pub backup_path: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDto {
    pub keys: u8,
    pub knobs: u8,
    pub layers: Vec<SnapshotLayerDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotLayerDto {
    pub index: u8,
    pub records: Vec<SnapshotRecordDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotRecordDto {
    pub slot: u8,
    pub layer: u8,
    pub kind: String,
    pub detail: String,
    pub raw: Vec<u8>,
}

impl From<DeviceSnapshot> for SnapshotDto {
    fn from(snapshot: DeviceSnapshot) -> Self {
        Self {
            keys: snapshot.layout.keys,
            knobs: snapshot.layout.knobs,
            layers: snapshot
                .layers
                .into_iter()
                .map(|layer| SnapshotLayerDto {
                    index: layer.index,
                    records: layer
                        .records
                        .into_iter()
                        .map(|record| {
                            let (kind, detail) = describe_kind(&record.kind);
                            SnapshotRecordDto {
                                slot: record.slot,
                                layer: record.layer,
                                kind,
                                detail,
                                raw: record.raw,
                            }
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

fn describe_kind(kind: &ReadKind) -> (String, String) {
    match kind {
        ReadKind::Keyboard { count, pairs } => {
            let detail = pairs
                .iter()
                .map(|(mods, key)| format!("{mods:02x}:{key:02x}"))
                .collect::<Vec<_>>()
                .join(" ");
            ("keyboard".into(), format!("{count} нажатий · {detail}"))
        }
        ReadKind::Media(usage) => ("media".into(), format!("0x{usage:04x}")),
        ReadKind::Mouse { action, bytes } => (
            "mouse".into(),
            format!("action {action} · {}", bytes.len()),
        ),
        ReadKind::Delay(ms) => ("delay".into(), format!("{ms} мс")),
        ReadKind::Led(code) => ("led".into(), format!("0x{code:02x}")),
        ReadKind::Unknown(code) => ("unknown".into(), format!("0x{code:02x}")),
    }
}
