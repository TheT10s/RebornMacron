mod commands;
mod input;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::AppState::default())
        .setup(|app| {
            let state = app.state::<commands::AppState>();
            input::spawn_recorder(
                std::sync::Arc::clone(&state.recording),
                std::sync::Arc::clone(&state.events),
                std::sync::Arc::clone(&state.last_ts),
            );
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_recording,
            commands::stop_recording,
            commands::execute_macro,
            commands::stop_execution,
            commands::register_hotkey
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
