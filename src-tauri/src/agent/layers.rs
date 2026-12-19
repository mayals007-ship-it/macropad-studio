use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use macropad_core::config::LedConfig;
use macropad_core::protocol::encode_led;
use macropad_core::usb::{write_all_checked, HidDevice};

use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LayerChanged {
    index: usize,
    id: String,
    name: String,
}

/// Switch the active virtual layer: update runtime state, notify the UI and
/// show the layer's LED color on the pad when it is available.
pub fn activate(app: &AppHandle, index: usize) -> Result<usize, String> {
    let (changed, led) = {
        let state = app.state::<AppState>();
        let loaded = state.loaded.lock();
        let layers = &loaded.applied.layers;
        if index >= layers.len() {
            return Err(format!("слой {} не найден", index + 1));
        }
        let previous = state.active_layer.swap(index, Ordering::SeqCst);
        let led = layers[index].led.clone();
        let changed = if previous != index {
            Some(LayerChanged {
                index,
                id: layers[index].id.clone(),
                name: layers[index].name.clone(),
            })
        } else {
            None
        };
        (changed, led)
    };

    if let Some(payload) = changed {
        let _ = app.emit("layer-changed", payload);
        apply_led(&led);
    }
    Ok(index)
}

/// Reset the active layer to the first one after a config has been written.
/// The first layer's LED is part of the written config, so no extra USB
/// command is needed here.
pub fn reset(app: &AppHandle) {
    let state = app.state::<AppState>();
    let previous = state.active_layer.swap(0, Ordering::SeqCst);
    if previous != 0 {
        if let Some(payload) = layer_payload(app, 0) {
            let _ = app.emit("layer-changed", payload);
        }
    }
}

fn layer_payload(app: &AppHandle, index: usize) -> Option<LayerChanged> {
    let state = app.state::<AppState>();
    let loaded = state.loaded.lock();
    let layer = loaded.applied.layers.get(index)?;
    Some(LayerChanged {
        index,
        id: layer.id.clone(),
        name: layer.name.clone(),
    })
}

fn apply_led(led: &LedConfig) {
    let Ok(packets) = encode_led(1, led) else {
        return;
    };
    let Ok(mut device) = HidDevice::open() else {
        return;
    };
    let _ = write_all_checked(&mut device, &packets);
}
