use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::State;

use macropad_core::config::{validate, AppPaths, Config, LedConfig, ValidationError};
use macropad_core::device::{read_snapshot, verify_snapshot, write_config, DeviceSnapshot};
use macropad_core::protocol::encode_led;
use macropad_core::script::{Runner, StdSleeper};
use macropad_core::trigger::allocate_triggers;
use macropad_core::usb::{write_all_checked, HidDevice};

use crate::agent::autostart;
use crate::dto::{AppStateDto, DeviceStatusDto, SnapshotDto, WriteReportDto};
use crate::executor::TauriExecutor;
use crate::state::AppState;

#[tauri::command]
pub fn get_state(state: State<'_, AppState>) -> AppStateDto {
    let loaded = state.loaded.lock();
    let validation = validate(&loaded.draft).err().unwrap_or_default();
    let device = state.device.lock().clone();

    AppStateDto {
        dirty: loaded.draft != loaded.applied,
        draft: loaded.draft.clone(),
        applied: loaded.applied.clone(),
        device,
        active_layer: state.active_layer.load(Ordering::SeqCst),
        validation,
        readback: state.readback.lock().clone(),
        backup_path: state.backup_path.lock().clone(),
        warnings: state.warnings.lock().clone(),
    }
}

#[tauri::command]
pub fn save_draft(
    config: Config,
    state: State<'_, AppState>,
) -> Result<Vec<ValidationError>, String> {
    let errors = validate(&config).err().unwrap_or_default();
    state
        .store
        .save_draft(&config)
        .map_err(|error| error.to_string())?;
    state.loaded.lock().draft = config;
    Ok(errors)
}

#[tauri::command]
pub fn detect_device(state: State<'_, AppState>) -> DeviceStatusDto {
    let status = state.detect_status();
    *state.device.lock() = status.clone();
    status
}

#[tauri::command]
pub fn read_device(state: State<'_, AppState>) -> Result<Option<SnapshotDto>, String> {
    let mut device = match HidDevice::open() {
        Ok(device) => device,
        Err(error) => {
            mark_device_error(&state, error.to_string());
            return Err(error.to_string());
        }
    };

    let snapshot = match read_snapshot(&mut device, 6, 1) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            mark_device_error(&state, error.to_string());
            return Err(error.to_string());
        }
    };

    let dto = snapshot.map(SnapshotDto::from);
    {
        let mut status = state.device.lock();
        status.connected = true;
        status.error = None;
        status.can_read = dto.is_some();
    }
    *state.readback.lock() = dto.clone();

    Ok(dto)
}

#[tauri::command]
pub fn write_device(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<WriteReportDto, String> {
    let mut draft = { state.loaded.lock().draft.clone() };

    allocate_triggers(&mut draft)
        .map_err(|error| format!("Не удалось назначить триггеры: {error}"))?;

    if let Err(errors) = validate(&draft) {
        let message = errors
            .iter()
            .map(|error| format!("{}: {}", error.path, error.message))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!("Исправьте ошибки конфигурации: {message}"));
    }

    let mut device = match HidDevice::open() {
        Ok(device) => device,
        Err(error) => {
            mark_device_error(&state, error.to_string());
            return Err(error.to_string());
        }
    };

    let before = read_snapshot(&mut device, 6, 1).ok().flatten();
    let mut warnings = Vec::new();
    let backup_path = match before.as_ref() {
        Some(snapshot) => match save_backup(state.store.paths(), snapshot) {
            Ok(path) => Some(path),
            Err(error) => {
                warnings.push(format!("Бэкап не создан: {error}"));
                None
            }
        },
        None => {
            warnings.push("Бэкап не создан: прошивка не отдала конфигурацию".into());
            None
        }
    };

    let stats = match write_config(&mut device, &draft) {
        Ok(stats) => stats,
        Err(error) => {
            mark_device_error(&state, error.to_string());
            return Err(error.to_string());
        }
    };

    let after = read_snapshot(&mut device, 6, 1).ok().flatten();
    let verified = after
        .as_ref()
        .map(|snapshot| verify_snapshot(&draft, snapshot));
    let readback = after.map(SnapshotDto::from);
    drop(device);

    state
        .store
        .commit(&draft)
        .map_err(|error| error.to_string())?;

    {
        let mut loaded = state.loaded.lock();
        loaded.draft = draft.clone();
        loaded.applied = draft.clone();
    }
    crate::agent::layers::reset(&app);
    state.device.lock().connected = true;
    state.device.lock().error = None;
    state.device.lock().can_read = readback.is_some();
    if let Some(snapshot) = readback.clone() {
        *state.readback.lock() = Some(snapshot);
    }
    *state.backup_path.lock() = backup_path.clone();

    let agent_warnings = state
        .agent
        .lock()
        .as_mut()
        .map(|agent| agent.reload(&draft))
        .unwrap_or_default();
    warnings.extend(agent_warnings);
    state.warnings.lock().extend(warnings.iter().cloned());

    Ok(WriteReportDto {
        bindings: stats.bindings,
        packets: stats.packets,
        verified,
        backup_path,
        warnings,
        readback,
        draft: draft.clone(),
    })
}

fn save_backup(paths: &AppPaths, snapshot: &DeviceSnapshot) -> Result<String, String> {
    let directory = paths.backups();
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;

    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let mut path = directory.join(format!("backup-{stamp}.json"));
    let mut suffix = 1;
    while path.exists() {
        path = directory.join(format!("backup-{stamp}-{suffix}.json"));
        suffix += 1;
    }

    let json = serde_json::to_vec_pretty(snapshot).map_err(|error| error.to_string())?;
    std::fs::write(&path, json).map_err(|error| error.to_string())?;
    Ok(path.display().to_string())
}

fn mark_device_error(state: &State<'_, AppState>, message: String) {
    let mut device = state.device.lock();
    device.connected = false;
    device.can_read = false;
    device.error = Some(message);
}

#[tauri::command]
pub fn backup_device(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let mut device = match HidDevice::open() {
        Ok(device) => device,
        Err(error) => {
            mark_device_error(&state, error.to_string());
            return Err(error.to_string());
        }
    };
    let snapshot = match read_snapshot(&mut device, 6, 1) {
        Ok(Some(snapshot)) => snapshot,
        Ok(None) => return Err("прошивка не отдаёт конфигурацию".to_string()),
        Err(error) => {
            mark_device_error(&state, error.to_string());
            return Err(error.to_string());
        }
    };

    let path = save_backup(state.store.paths(), &snapshot)?;
    *state.backup_path.lock() = Some(path.clone());
    *state.readback.lock() = Some(SnapshotDto::from(snapshot));
    Ok(Some(path))
}

#[tauri::command]
pub fn test_led(mode: String, color: String) -> Result<(), String> {
    let packets =
        encode_led(1, &LedConfig { mode, color }).map_err(|error| error.to_string())?;
    let mut device = HidDevice::open().map_err(|error| error.to_string())?;
    write_all_checked(&mut device, &packets).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn test_script(
    id: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let script = {
        state
            .loaded
            .lock()
            .draft
            .scripts
            .iter()
            .find(|script| script.id == id)
            .cloned()
            .ok_or_else(|| "Сценарий не найден".to_string())?
    };

    tauri::async_runtime::spawn_blocking(move || {
        let runner = Runner::new(
            Box::new(TauriExecutor::new(app)),
            Box::new(StdSleeper),
            Arc::new(AtomicBool::new(false)),
        );
        runner
            .run(&script)
            .map(|_| ())
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    autostart::set_autostart(enabled)
}

#[tauri::command]
pub fn get_autostart() -> bool {
    autostart::is_autostart_enabled()
}

#[tauri::command]
pub fn set_active_layer(index: usize, app: tauri::AppHandle) -> Result<usize, String> {
    crate::agent::layers::activate(&app, index)
}

#[tauri::command]
pub fn set_agent_paused(paused: bool, state: State<'_, AppState>) -> Result<bool, String> {
    let guard = state.agent.lock();
    let agent = guard
        .as_ref()
        .ok_or_else(|| "Агент не запущен".to_string())?;
    agent.set_paused(paused);
    Ok(paused)
}

#[tauri::command]
pub fn stop_scripts(state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.agent.lock();
    if let Some(agent) = guard.as_ref() {
        agent.stop_all();
    }
    Ok(())
}
