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
