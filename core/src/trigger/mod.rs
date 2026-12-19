use std::collections::HashSet;

use thiserror::Error;

use crate::config::{Binding, Config, LayerConfig};
use crate::protocol::{modifier_bits, parse_key};

pub const TRIGGER_PREFIXES: [&str; 4] = [
    "rctrl-ralt-rshift",
    "rctrl-ralt",
    "rctrl-rshift",
    "ralt-rshift",
];

pub const TRIGGER_KEYS: [&str; 12] = [
    "f13", "f14", "f15", "f16", "f17", "f18", "f19", "f20", "f21", "f22", "f23", "f24",
];

/// Physical controls in the stable order used for virtual-layer triggers.
pub const VIRTUAL_CONTROLS: [&str; 9] = [
    "btn-1", "btn-2", "btn-3", "btn-4", "btn-5", "btn-6", "knob-ccw", "knob-press", "knob-cw",
];

/// Each physical control gets its own fixed trigger in virtual-layer mode,
/// independent of the active layer. The first prefix / first nine keys of the
/// pool are reserved for that, so every button press reaches the agent.
pub fn control_trigger(control_id: &str) -> Option<String> {
    let index = VIRTUAL_CONTROLS.iter().position(|id| *id == control_id)?;
    Some(format!("{}-{}", TRIGGER_PREFIXES[0], TRIGGER_KEYS[index]))
}

pub fn is_rotation_control(control_id: &str) -> bool {
    control_id.starts_with("knob-ccw") || control_id.starts_with("knob-cw")
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TriggerError {
    #[error("пул триггеров исчерпан")]
    PoolExhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pressed {
    pub modifiers: u8,
    pub key: u8,
}

pub fn trigger_pool() -> Vec<String> {
    let mut pool = Vec::with_capacity(TRIGGER_PREFIXES.len() * TRIGGER_KEYS.len());
    for prefix in TRIGGER_PREFIXES {
        for key in TRIGGER_KEYS {
            pool.push(format!("{prefix}-{key}"));
        }
    }
    pool
}

pub fn allocate_triggers(config: &mut Config) -> Result<(), TriggerError> {
    // Virtual layers route every control through fixed control triggers, so
    // per-binding triggers are neither needed nor unique across layers.
    if config.uses_virtual_layers() {
        return Ok(());
    }

    let pool = trigger_pool();
    let available: HashSet<&str> = pool.iter().map(String::as_str).collect();
    let mut used = HashSet::new();

    // First pass: keep valid, unique triggers; clear the rest.
    for layer in &mut config.layers {
        for control in &mut layer.controls {
            if let Binding::Script { trigger, .. } = &mut control.binding {
                let keep = trigger
                    .as_ref()
                    .map(|value| value.to_ascii_lowercase())
                    .filter(|value| available.contains(value.as_str()))
                    .filter(|value| used.insert(value.clone()));
                *trigger = keep;
            }
        }
    }

    // Second pass: assign the first free trigger to every remaining script binding.
    for layer in &mut config.layers {
        for control in &mut layer.controls {
            if let Binding::Script {
                trigger: trigger @ None,
                ..
            } = &mut control.binding
            {
                let next = pool
                    .iter()
                    .find(|candidate| !used.contains(*candidate))
                    .cloned()
                    .ok_or(TriggerError::PoolExhausted)?;
                used.insert(next.clone());
                *trigger = Some(next);
            }
        }
    }

    Ok(())
}

pub fn trigger_bindings(config: &Config) -> Vec<(String, String)> {
    trigger_bindings_with_control(config)
        .into_iter()
        .map(|(trigger, script_id, _)| (trigger, script_id))
        .collect()
}

pub fn trigger_bindings_with_control(config: &Config) -> Vec<(String, String, String)> {
    let mut bindings = Vec::new();
    for layer in &config.layers {
        for control in &layer.controls {
            if let Binding::Script {
                script_id,
                trigger: Some(trigger),
            } = &control.binding
            {
                bindings.push((
                    trigger.clone(),
                    script_id.clone(),
                    control.id.clone(),
                ));
            }
        }
    }
    bindings
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentTarget {
    Script { script_id: String },
    Control { control_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentBinding {
    pub trigger: String,
    pub target: AgentTarget,
    pub is_rotation: bool,
}

/// Hotkeys the agent must register for the current config.
pub fn agent_bindings(config: &Config) -> Vec<AgentBinding> {
    if config.uses_virtual_layers() {
        return VIRTUAL_CONTROLS
            .iter()
            .filter_map(|control_id| {
                let trigger = control_trigger(control_id)?;
                Some(AgentBinding {
                    trigger,
                    target: AgentTarget::Control {
                        control_id: (*control_id).to_string(),
                    },
                    is_rotation: is_rotation_control(control_id),
                })
            })
            .collect();
    }

    trigger_bindings_with_control(config)
        .into_iter()
        .map(|(trigger, script_id, control_id)| AgentBinding {
            trigger,
            target: AgentTarget::Script { script_id },
            is_rotation: is_rotation_control(&control_id),
        })
        .collect()
}

/// Resolve a layer-switch action against the applied layer list.
pub fn resolve_layer_switch(
    current: usize,
    layers: &[LayerConfig],
    action: &crate::config::LayerSwitchAction,
) -> Option<usize> {
    action.target_index(current, layers)
}

pub fn should_throttle(last: Option<std::time::Instant>, now: std::time::Instant) -> bool {
    last.map(|last| now.duration_since(last) < std::time::Duration::from_millis(80))
        .unwrap_or(false)
}

pub fn matches_trigger(pressed: Pressed, trigger: &str) -> bool {
    let parts: Vec<&str> = trigger
        .split('-')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 2 {
        return false;
    }

    let Some(key) = parts.last() else {
        return false;
    };
    let Ok(key) = parse_key(key) else {
        return false;
    };
    let modifiers: Vec<String> = parts[..parts.len() - 1]
        .iter()
        .map(|part| (*part).to_string())
        .collect();
    let Ok(modifier_bits) = modifier_bits(&modifiers) else {
        return false;
    };

    pressed.key == key && pressed.modifiers == modifier_bits
}

#[cfg(test)]
mod tests;
