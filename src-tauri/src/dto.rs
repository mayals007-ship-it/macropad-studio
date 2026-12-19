use serde::Serialize;

use macropad_core::config::{Config, ValidationError};
use macropad_core::device::DeviceSnapshot;
use macropad_core::protocol::{key_name, media_name, ReadKind};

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
    pub active_layer: usize,
    pub validation: Vec<ValidationError>,
    pub readback: Option<SnapshotDto>,
    pub backup_path: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteReportDto {
    pub bindings: usize,
    pub packets: usize,
    pub verified: Option<bool>,
    pub backup_path: Option<String>,
    pub warnings: Vec<String>,
    pub readback: Option<SnapshotDto>,
    pub draft: Config,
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
            if pairs.len() == 1 && pairs[0] == (0, 0) {
                return ("keyboard".into(), "ничего".into());
            }
            let detail = pairs
                .iter()
                .map(|(mods, key)| {
                    let key = key_name(*key)
                        .map(|name| {
                            if name.len() == 1 {
                                name.to_ascii_uppercase()
                            } else {
                                name.to_string()
                            }
                        })
                        .unwrap_or_else(|| format!("<{key}>"));
                    format!("{}{key}", modifier_text(*mods))
                })
                .collect::<Vec<_>>()
                .join(" → ");
            ("keyboard".into(), format!("{count} · {detail}"))
        }
        ReadKind::Media(usage) => (
            "media".into(),
            media_name(*usage)
                .map(str::to_string)
                .unwrap_or_else(|| format!("0x{usage:04x}")),
        ),
        ReadKind::Mouse { action, bytes } => {
            let button = match bytes.get(2).copied().unwrap_or(0) {
                1 => "left",
                2 => "right",
                4 => "middle",
                3 => "left+right",
                _ => "—",
            };
            let detail = match action {
                1 => format!("клик · {button}"),
                3 => format!("колесо · {}", bytes.get(5).copied().unwrap_or(0) as i8),
                5 => format!(
                    "движение · {}, {}",
                    bytes.get(3).copied().unwrap_or(0) as i8,
                    bytes.get(4).copied().unwrap_or(0) as i8
                ),
                other => format!("action {other}"),
            };
            ("mouse".into(), detail)
        }
        ReadKind::Delay(ms) => ("delay".into(), format!("{ms} мс")),
        ReadKind::Led(code) => ("led".into(), format!("0x{code:02x}")),
        ReadKind::Unknown(code) => ("unknown".into(), format!("0x{code:02x}")),
    }
}

fn modifier_text(bits: u8) -> String {
    let mut parts = Vec::new();
    if bits & 0x01 != 0 {
        parts.push("Ctrl");
    }
    if bits & 0x02 != 0 {
        parts.push("Shift");
    }
    if bits & 0x04 != 0 {
        parts.push("Alt");
    }
    if bits & 0x08 != 0 {
        parts.push("Win");
    }
    if bits & 0x10 != 0 {
        parts.push("R.Ctrl");
    }
    if bits & 0x20 != 0 {
        parts.push("R.Shift");
    }
    if bits & 0x40 != 0 {
        parts.push("R.Alt");
    }
    if bits & 0x80 != 0 {
        parts.push("R.Win");
    }

    if parts.is_empty() {
        String::new()
    } else {
        format!("{}+", parts.join("+"))
    }
}
