use super::model::*;

pub fn default_config() -> Config {
    let controls = vec![
        key("btn-1", "Копировать", "c", &["ctrl"]),
        key("btn-2", "Вставить", "v", &["ctrl"]),
        media("btn-3", "Play/Pause", "play"),
        media("btn-4", "Mute", "mute"),
        media("btn-5", "Тише", "volumedown"),
        media("btn-6", "Громче", "volumeup"),
        wheel("knob-ccw", "Тише", -1),
        media("knob-press", "Mute", "mute"),
        wheel("knob-cw", "Громче", 1),
    ];

    Config {
        version: CONFIG_VERSION,
        device: DeviceConfig {
            vid: "1189".to_string(),
            pid: "8840".to_string(),
            model: "6-1".to_string(),
            layers: 1,
        },
        layers: vec![LayerConfig {
            id: "layer-1".to_string(),
            name: "Основной".to_string(),
            controls,
            led: LedConfig {
                mode: "backlight".to_string(),
                color: "cyan".to_string(),
            },
        }],
        scripts: vec![],
        settings: Settings::default(),
    }
}

fn key(id: &str, label: &str, key: &str, modifiers: &[&str]) -> Control {
    Control {
        id: id.to_string(),
        label: label.to_string(),
        binding: Binding::Native {
            action: NativeAction::Key {
                key: key.to_string(),
                modifiers: modifiers.iter().map(|m| (*m).to_string()).collect(),
            },
        },
    }
}

fn media(id: &str, label: &str, key: &str) -> Control {
    Control {
        id: id.to_string(),
        label: label.to_string(),
        binding: Binding::Native {
            action: NativeAction::Media { key: key.to_string() },
        },
    }
}

fn wheel(id: &str, label: &str, delta: i8) -> Control {
    Control {
        id: id.to_string(),
        label: label.to_string(),
        binding: Binding::Native {
            action: NativeAction::Mouse {
                action: MouseAction::Wheel {
                    delta,
                    modifiers: vec![],
                },
            },
        },
    }
}
