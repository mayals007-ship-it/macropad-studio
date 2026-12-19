use std::time::Duration;

use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

/// Stop scripts, refuse new input injection, and wait for an in-flight chord
/// to finish before the process exits.
pub fn prepare_exit(app: &AppHandle) {
    crate::win::input::begin_shutdown();
    let state = app.state::<AppState>();
    {
        let guard = state.agent.lock();
        if let Some(agent) = guard.as_ref() {
            agent.set_paused(true);
            agent.stop_all();
        }
    }
    crate::win::input::wait_idle(Duration::from_millis(400));
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Открыть", true, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", "Пауза агента", true, false, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", "Остановить сценарии", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &pause, &stop, &quit])?;
    let pause_for_event = pause.clone();

    let mut builder = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "open" => show_window(app),
            "pause" => {
                let state = app.state::<AppState>();
                let desired = pause_for_event.is_checked().unwrap_or(false);
                let guard = state.agent.lock();
                if let Some(agent) = guard.as_ref() {
                    agent.set_paused(desired);
                }
            }
            "stop" => {
                let state = app.state::<AppState>();
                let guard = state.agent.lock();
                if let Some(agent) = guard.as_ref() {
                    agent.stop_all();
                }
            }
            "quit" => {
                prepare_exit(app);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    let tray = builder.build(app)?;
    std::mem::forget(tray);
    Ok(())
}

fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
