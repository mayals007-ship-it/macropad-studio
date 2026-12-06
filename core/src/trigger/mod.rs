use std::collections::HashSet;

use thiserror::Error;

use crate::config::{Binding, Config};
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
