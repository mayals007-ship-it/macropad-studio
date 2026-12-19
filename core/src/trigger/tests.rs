use crate::config::{default_config, Binding, Config};

use super::*;

fn trigger_of(config: &Config, id: &str) -> String {
    config
        .layers
        .iter()
        .flat_map(|layer| &layer.controls)
        .find(|control| control.id == id)
        .and_then(|control| match &control.binding {
            Binding::Script {
                trigger: Some(trigger),
                ..
            } => Some(trigger.clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn allocates_unique_triggers_for_script_bindings() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "a".into(),
        trigger: None,
    };
    config.layers[0].controls[1].binding = Binding::Script {
        script_id: "b".into(),
        trigger: None,
    };

    allocate_triggers(&mut config).unwrap();
    let first = trigger_of(&config, "btn-1");
    let second = trigger_of(&config, "btn-2");
    assert_ne!(first, second);
    assert!(first.starts_with("rctrl-ralt-rshift-f"));
}

#[test]
fn reuses_existing_valid_trigger() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "a".into(),
        trigger: Some("rctrl-ralt-f13".into()),
    };

    allocate_triggers(&mut config).unwrap();
    assert_eq!(trigger_of(&config, "btn-1"), "rctrl-ralt-f13");
}

#[test]
fn replaces_duplicate_or_invalid_triggers() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "a".into(),
        trigger: Some("rctrl-ralt-f13".into()),
    };
    config.layers[0].controls[1].binding = Binding::Script {
        script_id: "b".into(),
        trigger: Some("rctrl-ralt-f13".into()),
    };

    allocate_triggers(&mut config).unwrap();
    let first = trigger_of(&config, "btn-1");
    let second = trigger_of(&config, "btn-2");
    assert_eq!(first, "rctrl-ralt-f13");
    assert_ne!(second, first);
}

#[test]
fn trigger_pool_has_48_combinations() {
    assert_eq!(trigger_pool().len(), 48);
}

#[test]
fn trigger_bindings_returns_script_pairs() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "a".into(),
        trigger: Some("rctrl-ralt-f13".into()),
    };
    let bindings = trigger_bindings(&config);
    assert_eq!(bindings, vec![("rctrl-ralt-f13".to_string(), "a".to_string())]);
}

#[test]
fn trigger_bindings_include_control_id() {
    let mut config = default_config();
    config.layers[0].controls[0].binding = Binding::Script {
        script_id: "a".into(),
        trigger: Some("rctrl-ralt-f13".into()),
    };
    let bindings = trigger_bindings_with_control(&config);
    assert_eq!(
        bindings,
        vec![(
            "rctrl-ralt-f13".to_string(),
            "a".to_string(),
            "btn-1".to_string()
        )]
    );
}

fn virtual_config() -> Config {
    let mut config = default_config();
    let mut second = config.layers[0].clone();
    second.id = "layer-2".into();
    second.name = "Слой 2".into();
    config.layers.push(second);
    config
}

#[test]
fn virtual_layers_register_one_fixed_trigger_per_control() {
    let bindings = agent_bindings(&virtual_config());
    assert_eq!(bindings.len(), 9);
    assert_eq!(bindings[0].trigger, "rctrl-ralt-rshift-f13");
    assert_eq!(
        bindings[0].target,
        AgentTarget::Control {
            control_id: "btn-1".into()
        }
    );
    assert_eq!(bindings[8].trigger, "rctrl-ralt-rshift-f21");
    assert!(!bindings[0].is_rotation);
    assert!(bindings[6].is_rotation);
    assert!(bindings[8].is_rotation);
}

#[test]
fn allocate_triggers_is_noop_for_virtual_layers() {
    let mut config = virtual_config();
    for layer in &mut config.layers {
        for control in &mut layer.controls {
            control.binding = Binding::Script {
                script_id: "a".into(),
                trigger: None,
            };
        }
    }
    allocate_triggers(&mut config).unwrap();
    for layer in &config.layers {
        for control in &layer.controls {
            match &control.binding {
                Binding::Script { trigger, .. } => assert!(trigger.is_none()),
                other => panic!("unexpected binding: {other:?}"),
            }
        }
    }
}

#[test]
fn rotation_throttle_is_eighty_milliseconds() {
    let now = std::time::Instant::now();
    assert!(!should_throttle(None, now));
    assert!(should_throttle(Some(now), now));
    assert!(!should_throttle(
        Some(now - std::time::Duration::from_millis(100)),
        now
    ));
}

#[test]
fn trigger_matcher_accepts_right_modifiers() {
    assert!(matches_trigger(
        Pressed {
            modifiers: 0x10 | 0x40 | 0x20,
            key: 0x68,
        },
        "rctrl-ralt-rshift-f13"
    ));
}

#[test]
fn trigger_matcher_rejects_wrong_key() {
    assert!(!matches_trigger(
        Pressed {
            modifiers: 0x10 | 0x40 | 0x20,
            key: 0x69,
        },
        "rctrl-ralt-rshift-f13"
    ));
}
