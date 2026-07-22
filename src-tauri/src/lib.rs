mod brightness;
mod commands;
mod settings;
mod tray;

use commands::AppState;
use log::info;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .init();

    let app_state = AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_shell::init())
        .manage(app_state)
        .setup(|app| {
            tray::create_tray(app.handle())?;
            info!("Screen Flashlight started");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_brightness_info,
            commands::set_brightness,
            commands::get_settings,
            commands::update_settings,
            commands::set_startup_setting,
            commands::toggle_flashlight,
            commands::flashlight_on_cmd,
            commands::flashlight_off_cmd,
            commands::get_flashlight_state,
            commands::emergency_exit,
        ])
        .run(tauri::generate_context!())
        .expect("error while running screen flashlight");
}
