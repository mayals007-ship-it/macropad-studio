use super::*;

#[test]
fn default_config_is_six_buttons_one_knob_one_layer() {
    let c = default_config();
    assert_eq!(c.device.model, "6-1");
    assert_eq!(c.layers.len(), 1);
    assert_eq!(c.layers[0].controls.len(), 9); // 6 + ccw + press + cw
    assert_eq!(c.layers[0].controls[0].id, "btn-1");
    assert_eq!(c.layers[0].controls[6].id, "knob-ccw");
}

#[test]
fn config_roundtrips_through_json() {
    let c = default_config();
    let json = serde_json::to_string_pretty(&c).unwrap();
    let back: Config = serde_json::from_str(&json).unwrap();
    assert_eq!(c, back);
}

#[test]
fn draft_and_applied_are_independent() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(AppPaths::from_root(dir.path().to_path_buf()));
    let mut draft = default_config();
    draft.layers[0].controls[0].label = "Черновик".into();
    store.save_draft(&draft).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.applied.layers[0].controls[0].label, "Копировать");
    assert_eq!(loaded.draft.layers[0].controls[0].label, "Черновик");
    store.commit(&draft).unwrap();
    assert_eq!(store.load().unwrap().applied.layers[0].controls[0].label, "Черновик");
}

#[test]
fn validation_rejects_sequence_over_18() {
    let mut c = default_config();
    c.layers[0].controls[0].binding = Binding::Native {
        action: NativeAction::Sequence {
            chords: (0..19)
                .map(|_| Chord { key: "a".into(), modifiers: vec![] })
                .collect(),
            delay_ms: 0,
        },
    };
    let errs = validate(&c).unwrap_err();
    assert!(errs
        .iter()
        .any(|e| e.path.contains("controls[0]") && e.message.contains("18")));
}

#[test]
fn validation_rejects_delay_over_6000() {
    let mut c = default_config();
    c.layers[0].controls[0].binding = Binding::Native {
        action: NativeAction::Sequence {
            chords: vec![Chord { key: "a".into(), modifiers: vec![] }],
            delay_ms: 6001,
        },
    };
    assert!(validate(&c).is_err());
}

#[test]
fn legacy_json_without_settings_gets_defaults() {
    let json = r#"{
      "version": 1,
      "device": {"vid":"1189","pid":"8840","model":"6-1","layers":1},
      "layers": [],
      "scripts": []
    }"#;
    let c: Config = serde_json::from_str(json).unwrap();
    assert_eq!(c.settings.script_concurrency, Concurrency::Restart);
    assert!(c.settings.close_to_tray);
}

#[test]
fn corrupt_config_is_quarantined_and_defaults_load() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::from_root(dir.path().to_path_buf());
    std::fs::create_dir_all(paths.backups()).unwrap();
    std::fs::write(paths.applied(), "{ this is not valid json").unwrap();

    let store = ConfigStore::new(paths.clone());
    let (loaded, warnings) = store.load_recovering();

    assert_eq!(loaded.applied.layers.len(), 1);
    assert_eq!(loaded.draft.layers.len(), 1);
    assert!(!warnings.is_empty());
    assert!(warnings.iter().any(|warning| warning.contains("повреждена")));

    let names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    assert!(
        names.iter().any(|name| name.contains(".corrupt-")),
        "corrupt file was not quarantined: {names:?}"
    );
}

#[test]
fn validation_rejects_unknown_native_key() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::Native {
        action: NativeAction::Key {
            key: "definitely-not-a-key".into(),
            modifiers: vec![],
        },
    };
    let errors = validate(&config).unwrap_err();
    assert!(errors
        .iter()
        .any(|error| error.path.contains("action.key") && error.message.contains("неизвестная")));
}

#[test]
fn validation_rejects_unknown_script_hotkey() {
    let mut config = default_config();
    config.scripts.push(Script {
        id: "s".into(),
        name: "Сценарий".into(),
        concurrency: Concurrency::Inherit,
        steps: vec![Step::Hotkey {
            key: "definitely-not-a-key".into(),
            modifiers: vec![],
            delay_after: 0,
        }],
    });
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "s".into(),
        trigger: None,
    };
    let errors = validate(&config).unwrap_err();
    assert!(errors
        .iter()
        .any(|error| error.path.contains("steps[0].key") && error.message.contains("неизвестная")));
}

#[test]
fn validation_rejects_duplicate_control_ids() {
    let mut config = default_config();
    config.layers[0].controls[1].id = "btn-1".into();
    let errors = validate(&config).unwrap_err();
    assert!(errors.iter().any(|error| error.message.contains("несколько раз")));
    assert!(errors.iter().any(|error| error.message.contains("не хватает")));
}

fn virtual_config() -> Config {
    let mut config = default_config();
    let mut second = config.layers[0].clone();
    second.id = "layer-2".into();
    second.name = "Слой 2".into();
    second.controls[0].binding = Binding::Native {
        action: NativeAction::Key {
            key: "v".into(),
            modifiers: vec!["ctrl".into()],
        },
    };
    config.layers.push(second);
    config
}

#[test]
fn virtual_layers_are_valid_on_single_layer_hardware() {
    let config = virtual_config();
    assert!(config.uses_virtual_layers());
    assert_eq!(config.device.layers, 1);
    assert!(validate(&config).is_ok());
}

#[test]
fn validation_rejects_more_than_three_virtual_layers() {
    let mut config = virtual_config();
    let mut third = config.layers[0].clone();
    third.id = "layer-3".into();
    third.name = "Слой 3".into();
    config.layers.push(third);
    let mut fourth = config.layers[0].clone();
    fourth.id = "layer-4".into();
    fourth.name = "Слой 4".into();
    config.layers.push(fourth);
    let errors = validate(&config).unwrap_err();
    assert!(errors
        .iter()
        .any(|error| error.path == "layers" && error.message.contains("от 1 до 3")));
}

#[test]
fn layer_switch_requires_virtual_layers() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::LayerSwitch {
        action: LayerSwitchAction::Next,
    };
    let errors = validate(&config).unwrap_err();
    assert!(errors
        .iter()
        .any(|error| error.path.contains("controls[0]") && error.message.contains("2–3")));
}

#[test]
fn layer_switch_set_requires_existing_layer() {
    let mut config = virtual_config();
    config.layers[1].controls[0].binding = Binding::LayerSwitch {
        action: LayerSwitchAction::Set {
            layer_id: "layer-2".into(),
        },
    };
    assert!(validate(&config).is_ok());

    config.layers[1].controls[0].binding = Binding::LayerSwitch {
        action: LayerSwitchAction::Set {
            layer_id: "layer-9".into(),
        },
    };
    let errors = validate(&config).unwrap_err();
    assert!(errors.iter().any(|error| error.message.contains("layer-9")));
}

#[test]
fn layer_switch_action_resolves_next_prev_and_set() {
    let config = virtual_config();
    let layers = &config.layers;
    assert_eq!(LayerSwitchAction::Next.target_index(0, layers), Some(1));
    assert_eq!(LayerSwitchAction::Next.target_index(1, layers), Some(0));
    assert_eq!(LayerSwitchAction::Prev.target_index(0, layers), Some(1));
    assert_eq!(LayerSwitchAction::Prev.target_index(1, layers), Some(0));
    assert_eq!(
        LayerSwitchAction::Set {
            layer_id: "layer-2".into()
        }
        .target_index(0, layers),
        Some(1)
    );
    assert_eq!(
        LayerSwitchAction::Set {
            layer_id: "missing".into()
        }
        .target_index(0, layers),
        None
    );
}
