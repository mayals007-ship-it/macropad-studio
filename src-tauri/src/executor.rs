use std::thread::sleep;
use std::time::Duration;

use macropad_core::config::NativeAction;
use macropad_core::script::{ActionExecutor, Step};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::win::{input, shell, window};

pub struct TauriExecutor {
    app: AppHandle,
}

impl TauriExecutor {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

/// Run a native pad action through Windows input APIs. Used for virtual
/// layers, where the physical device only emits a trigger hotkey.
pub fn execute_native_action(action: &NativeAction) -> Result<(), String> {
    match action {
        NativeAction::Key { key, modifiers } => input::send_key(key, modifiers),
        NativeAction::Sequence { chords, delay_ms } => {
            for (index, chord) in chords.iter().enumerate() {
                input::send_key(&chord.key, &chord.modifiers)?;
                if index + 1 < chords.len() && *delay_ms > 0 {
                    sleep(Duration::from_millis(*delay_ms as u64));
                }
            }
            Ok(())
        }
        NativeAction::Media { key } => input::media_key(key),
        NativeAction::Mouse { action } => input::mouse_action(action),
        NativeAction::None => Ok(()),
    }
}

impl ActionExecutor for TauriExecutor {
    fn execute(&self, step: &Step) -> Result<(), String> {
        match step {
            Step::Launch { path, args, .. } => shell::open_path(path, args),
            Step::OpenUrl { url, .. } => shell::open_url(url),
            Step::RunCommand {
                command,
                shell: command_shell,
                wait,
                ..
            } => shell::run_command(command, *command_shell, *wait),
            Step::Hotkey { key, modifiers, .. } => input::send_key(key, modifiers),
            Step::TypeText {
                text, interval_ms, ..
            } => input::type_text(text, *interval_ms),
            Step::Delay { ms } => {
                sleep(Duration::from_millis(*ms));
                Ok(())
            }
            Step::MouseClick { button, double, .. } => input::mouse_click(button, *double),
            Step::MouseMove { dx, dy, .. } => input::mouse_move(*dx, *dy),
            Step::MouseScroll { delta, .. } => input::mouse_scroll(*delta),
            Step::Media { key, .. } => input::media_key(key),
            Step::Notify { title, body, .. } => self
                .app
                .notification()
                .builder()
                .title(title)
                .body(body)
                .show()
                .map_err(|error| error.to_string()),
            Step::FocusWindow { title, .. } => window::focus_window(title),
        }
    }
}
