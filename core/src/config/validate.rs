use serde::Serialize;
use std::collections::HashSet;

use super::model::*;
use crate::protocol::{media_usage, modifier_bits, parse_key};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationError {
    pub path: String,
    pub message: String,
}

impl ValidationError {
    fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

const CONTROL_IDS: [&str; 9] = [
    "btn-1",
    "btn-2",
    "btn-3",
    "btn-4",
    "btn-5",
    "btn-6",
    "knob-ccw",
    "knob-press",
    "knob-cw",
];

const LED_MODES: [&str; 6] = ["off", "backlight", "shock", "shock2", "press", "white"];
const LED_COLORS: [&str; 8] = [
    "white", "red", "orange", "yellow", "green", "cyan", "blue", "purple",
];

pub fn validate(config: &Config) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();

    if config.device.layers != 1 && config.device.layers != 3 {
        push(
            &mut errors,
            "device.layers",
            "поддерживается 1 или 3 слоя",
        );
    }
    if config.device.model == "6-1" {
        if config.device.layers != 1 {
            push(
                &mut errors,
                "device.layers",
                "модель 6-1 имеет один аппаратный слой",
            );
        }
        if config.layers.is_empty() || config.layers.len() > 3 {
            push(
                &mut errors,
                "layers",
                "поддерживается от 1 до 3 виртуальных слоёв",
            );
        }
    } else if config.layers.len() != config.device.layers as usize {
        push(
            &mut errors,
            "layers",
            format!(
                "устройство заявляет {} слоя(ёв), а в конфиге {}",
                config.device.layers,
                config.layers.len()
            ),
        );
    }

    let virtual_layers = config.layers.len() > 1;
    let layer_ids: HashSet<&str> = config.layers.iter().map(|layer| layer.id.as_str()).collect();
    let mut triggers = HashSet::new();
    let script_ids: HashSet<&str> = config.scripts.iter().map(|s| s.id.as_str()).collect();

    for (layer_idx, layer) in config.layers.iter().enumerate() {
        let base = format!("layers[{layer_idx}]");
        if layer.id.trim().is_empty() {
            push(&mut errors, format!("{base}.id"), "id слоя не может быть пустым");
        }
        if layer.name.trim().is_empty() {
            push(&mut errors, format!("{base}.name"), "название слоя пустое");
        }
        if layer.controls.len() != CONTROL_IDS.len() {
            push(
                &mut errors,
                format!("{base}.controls"),
                format!(
                    "ожидается {} контролов, найдено {}",
                    CONTROL_IDS.len(),
                    layer.controls.len()
                ),
            );
        }

        let mut control_ids = HashSet::new();

        for (control_idx, control) in layer.controls.iter().enumerate() {
            let cpath = format!("{base}.controls[{control_idx}]");
            if control.id.trim().is_empty() {
                push(&mut errors, format!("{cpath}.id"), "id контрола пустой");
            }
            if !CONTROL_IDS.contains(&control.id.as_str()) {
                push(
                    &mut errors,
                    format!("{cpath}.id"),
                    format!("неизвестный контрол {}", control.id),
                );
            } else if !control_ids.insert(control.id.as_str()) {
                push(
                    &mut errors,
                    format!("{cpath}.id"),
                    format!("контрол {} указан несколько раз", control.id),
                );
            }
            if control.label.chars().count() > 40 {
                push(
                    &mut errors,
                    format!("{cpath}.label"),
                    "название длиннее 40 символов",
                );
            }

            match &control.binding {
                Binding::Native { action } => validate_action(&mut errors, &cpath, action),
                Binding::Script { script_id, trigger } => {
                    if !script_ids.contains(script_id.as_str()) {
                        push(
                            &mut errors,
                            format!("{cpath}.scriptId"),
                            format!("сценарий {script_id} не найден"),
                        );
                    }
                    if !virtual_layers {
                        if let Some(trigger) = trigger {
                            if trigger.trim().is_empty() {
                                push(
                                    &mut errors,
                                    format!("{cpath}.trigger"),
                                    "триггер не может быть пустым",
                                );
                            } else if !triggers.insert(trigger.to_ascii_lowercase()) {
                                push(
                                    &mut errors,
                                    format!("{cpath}.trigger"),
                                    format!("триггер {trigger} уже занят"),
                                );
                            }
                        }
                    }
                }
                Binding::LayerSwitch { action } => {
                    if !virtual_layers {
                        push(
                            &mut errors,
                            format!("{cpath}.action"),
                            "переключение слоёв доступно при 2–3 слоях",
                        );
                    }
                    if let LayerSwitchAction::Set { layer_id } = action {
                        if !layer_ids.contains(layer_id.as_str()) {
                            push(
                                &mut errors,
                                format!("{cpath}.action.layerId"),
                                format!("слой {layer_id} не найден"),
                            );
                        }
                    }
                }
            }
        }

        for expected in CONTROL_IDS {
            if !control_ids.contains(expected) {
                push(
                    &mut errors,
                    format!("{base}.controls"),
                    format!("не хватает контрола {expected}"),
                );
            }
        }

        if !LED_MODES.contains(&layer.led.mode.as_str()) {
            push(
                &mut errors,
                format!("{base}.led.mode"),
                format!("неизвестный режим подсветки {}", layer.led.mode),
            );
        }
        if !LED_COLORS.contains(&layer.led.color.as_str()) {
            push(
                &mut errors,
                format!("{base}.led.color"),
                format!("неизвестный цвет подсветки {}", layer.led.color),
            );
        }
    }

    let mut ids = HashSet::new();
    for (script_idx, script) in config.scripts.iter().enumerate() {
        if !ids.insert(script.id.as_str()) {
            push(
                &mut errors,
                format!("scripts[{script_idx}].id"),
                format!("id сценария {} повторяется", script.id),
            );
        }
        if let Err(mut script_errors) = validate_script(script) {
            for error in &mut script_errors {
                error.path = format!("scripts[{script_idx}].{}", error.path);
            }
            errors.append(&mut script_errors);
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub fn validate_script(script: &Script) -> Result<(), Vec<ValidationError>> {
    let mut errors = Vec::new();
    if script.id.trim().is_empty() {
        push(&mut errors, "id", "id сценария пустой");
    }
    if script.name.trim().is_empty() {
        push(&mut errors, "name", "название сценария пустое");
    }
    if script.name.chars().count() > 60 {
        push(&mut errors, "name", "название длиннее 60 символов");
    }

    for (step_idx, step) in script.steps.iter().enumerate() {
        let path = format!("steps[{step_idx}]");
        match step {
            Step::Launch { path: executable, .. } => {
                if executable.trim().is_empty() {
                    push(&mut errors, format!("{path}.path"), "путь не может быть пустым");
                }
            }
            Step::OpenUrl { url, .. } => {
                if !(url.starts_with("http://")
                    || url.starts_with("https://")
                    || url.starts_with("file://"))
                {
                    push(
                        &mut errors,
                        format!("{path}.url"),
                        "ссылка должна начинаться с http://, https:// или file://",
                    );
                }
            }
            Step::RunCommand { command, .. } => {
                if command.trim().is_empty() {
                    push(
                        &mut errors,
                        format!("{path}.command"),
                        "команда не может быть пустой",
                    );
                }
            }
            Step::Hotkey { key, modifiers, .. } => {
                if key.trim().is_empty() {
                    push(&mut errors, format!("{path}.key"), "клавиша не указана");
                } else if let Err(error) = parse_key(key) {
                    push(&mut errors, format!("{path}.key"), error.to_string());
                }
                validate_modifiers(&mut errors, &format!("{path}.modifiers"), modifiers);
            }
            Step::TypeText { interval_ms, .. } => {
                if *interval_ms > 1000 {
                    push(
                        &mut errors,
                        format!("{path}.intervalMs"),
                        "интервал не больше 1000 мс",
                    );
                }
            }
            Step::Delay { ms } => {
                if *ms > 600_000 {
                    push(&mut errors, format!("{path}.ms"), "пауза не больше 600000 мс");
                }
            }
            Step::MouseClick { button, .. } => {
                if !matches!(button.as_str(), "left" | "right" | "middle") {
                    push(
                        &mut errors,
                        format!("{path}.button"),
                        "кнопка мыши: left, right или middle",
                    );
                }
            }
            Step::MouseMove { .. } => {}
            Step::MouseScroll { delta, .. } => {
                if delta.unsigned_abs() > 1000 {
                    push(
                        &mut errors,
                        format!("{path}.delta"),
                        "прокрутка не больше 1000 шагов",
                    );
                }
            }
            Step::Media { key, .. } => {
                if media_usage(key).is_none() {
                    push(
                        &mut errors,
                        format!("{path}.key"),
                        format!("неизвестная медиа-клавиша {key}"),
                    );
                }
            }
            Step::Notify { .. } => {}
            Step::FocusWindow { title, .. } => {
                if title.trim().is_empty() {
                    push(&mut errors, format!("{path}.title"), "заголовок окна пустой");
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn validate_action(errors: &mut Vec<ValidationError>, base: &str, action: &NativeAction) {
    match action {
        NativeAction::Key { key, modifiers } => {
            if key.trim().is_empty() {
                push(errors, format!("{base}.action.key"), "клавиша не указана");
            } else if let Err(error) = parse_key(key) {
                push(errors, format!("{base}.action.key"), error.to_string());
            }
            validate_modifiers(errors, &format!("{base}.action.modifiers"), modifiers);
        }
        NativeAction::Sequence { chords, delay_ms } => {
            if chords.is_empty() {
                push(
                    errors,
                    format!("{base}.action.chords"),
                    "последовательность пустая",
                );
            }
            if chords.len() > 18 {
                push(
                    errors,
                    format!("{base}.action.chords"),
                    "в последовательности не больше 18 нажатий",
                );
            }
            if *delay_ms > 6000 {
                push(
                    errors,
                    format!("{base}.action.delayMs"),
                    "задержка не больше 6000 мс",
                );
            }
            for (idx, chord) in chords.iter().enumerate() {
                if chord.key.trim().is_empty() {
                    push(
                        errors,
                        format!("{base}.action.chords[{idx}].key"),
                        "клавиша не указана",
                    );
                } else if let Err(error) = parse_key(&chord.key) {
                    push(
                        errors,
                        format!("{base}.action.chords[{idx}].key"),
                        error.to_string(),
                    );
                }
                validate_modifiers(
                    errors,
                    &format!("{base}.action.chords[{idx}].modifiers"),
                    &chord.modifiers,
                );
            }
        }
        NativeAction::Media { key } => {
            if media_usage(key).is_none() {
                push(
                    errors,
                    format!("{base}.action.key"),
                    format!("неизвестная медиа-клавиша {key}"),
                );
            }
        }
        NativeAction::Mouse { action } => match action {
            MouseAction::Click { button, .. } => {
                if !matches!(button.as_str(), "left" | "right" | "middle") {
                    push(
                        errors,
                        format!("{base}.action.button"),
                        "кнопка мыши: left, right или middle",
                    );
                }
            }
            MouseAction::Wheel { .. } | MouseAction::Move { .. } => {}
        },
        NativeAction::None => {}
    }
}

fn validate_modifiers(errors: &mut Vec<ValidationError>, path: &str, modifiers: &[String]) {
    if let Err(error) = modifier_bits(modifiers) {
        push(errors, path, error.to_string());
    }
}

fn push(errors: &mut Vec<ValidationError>, path: impl Into<String>, message: impl Into<String>) {
    errors.push(ValidationError::new(path, message));
}
