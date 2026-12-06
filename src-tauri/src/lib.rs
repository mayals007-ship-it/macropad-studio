mod commands;
mod dto;
mod executor;
mod state;
mod win;

use tauri::Manager;

use state::AppState;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let state = AppState::new()
                .map_err(|error| Box::<dyn std::error::Error>::from(error.to_string()))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::save_draft,
            commands::detect_device,
            commands::read_device,
            commands::write_device,
            commands::test_led,
            commands::test_script,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
