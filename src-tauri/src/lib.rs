mod agent;
mod commands;
mod dto;
mod executor;
mod logging;
mod state;
mod win;

use tauri::{Manager, WindowEvent};

use agent::HotkeyAgent;
use state::AppState;

pub fn run() {
    if let Some(data) = dirs::data_dir() {
        logging::init(&data.join("MacroPadStudio"));
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let state = AppState::new()
                .map_err(|error| Box::<dyn std::error::Error>::from(error.to_string()))?;
            let applied = state.loaded.lock().applied.clone();
            app.manage(state);

            match HotkeyAgent::start(app.handle().clone()) {
                Ok(agent) => {
                    let warnings = agent.reload(&applied);
                    for warning in &warnings {
                        eprintln!("agent: {warning}");
                    }
                    let state = app.state::<AppState>();
                    state.warnings.lock().extend(warnings);
                    *state.agent.lock() = Some(agent);
                }
                Err(error) => eprintln!("agent: {error}"),
            }

            if let Err(error) = agent::tray::build(app.handle()) {
                eprintln!("tray: {error}");
            }

            if !std::env::args().any(|argument| argument == "--autostart") {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if app.state::<AppState>().close_to_tray() {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    agent::tray::prepare_exit(app);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::save_draft,
            commands::detect_device,
            commands::read_device,
            commands::backup_device,
            commands::write_device,
            commands::test_led,
            commands::test_script,
            commands::set_autostart,
            commands::get_autostart,
            commands::set_active_layer,
            commands::set_agent_paused,
            commands::stop_scripts,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
