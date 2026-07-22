use crate::brightness;
use crate::settings;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, Window};
use std::sync::Mutex;

pub struct AppState {
    pub flashlight_on: Mutex<bool>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            flashlight_on: Mutex::new(false),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrightnessInfo {
    pub current: Option<u32>,
    pub supported: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlashlightState {
    pub on: bool,
}

#[tauri::command]
pub fn get_brightness_info() -> BrightnessInfo {
    let current = brightness::get_current_brightness();
    let supported = brightness::brightness_supported();
    let message = if supported {
        format!("Brightness: {}%", current.unwrap_or(0))
    } else {
        "This display does not support software brightness control.".to_string()
    };

    BrightnessInfo {
        current,
        supported,
        message,
    }
}

#[tauri::command]
pub fn set_brightness(percent: u32) -> Result<(), String> {
    if !brightness::set_brightness(percent) {
        return Err("Failed to set brightness".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn get_settings() -> settings::AppSettings {
    settings::load_settings()
}

#[tauri::command]
pub fn update_settings(new_settings: settings::AppSettings) -> Result<(), String> {
    settings::save_settings(&new_settings)?;

    if new_settings.start_with_windows {
        settings::set_startup(true)?;
    } else {
        settings::set_startup(false)?;
    }

    Ok(())
}

#[tauri::command]
pub fn set_startup_setting(enabled: bool) -> Result<(), String> {
    settings::set_startup(enabled)
}

#[tauri::command]
pub fn toggle_flashlight(state: State<AppState>, window: Window) -> Result<FlashlightState, String> {
    let mut flashlight_on = state.flashlight_on.lock().map_err(|e| e.to_string())?;

    if *flashlight_on {
        turn_off_flashlight_internal(&window)?;
        *flashlight_on = false;
    } else {
        turn_on_flashlight_internal(&window)?;
        *flashlight_on = true;
    }

    let _ = window.emit("flashlight-changed", *flashlight_on);

    Ok(FlashlightState { on: *flashlight_on })
}

#[tauri::command]
pub fn flashlight_on_cmd(state: State<AppState>, window: Window) -> Result<FlashlightState, String> {
    let mut flashlight_on = state.flashlight_on.lock().map_err(|e| e.to_string())?;

    if !*flashlight_on {
        turn_on_flashlight_internal(&window)?;
        *flashlight_on = true;
    }

    let _ = window.emit("flashlight-changed", *flashlight_on);

    Ok(FlashlightState { on: *flashlight_on })
}

#[tauri::command]
pub fn flashlight_off_cmd(state: State<AppState>, window: Window) -> Result<FlashlightState, String> {
    let mut flashlight_on = state.flashlight_on.lock().map_err(|e| e.to_string())?;

    if *flashlight_on {
        turn_off_flashlight_internal(&window)?;
        *flashlight_on = false;
    }

    let _ = window.emit("flashlight-changed", *flashlight_on);

    Ok(FlashlightState { on: *flashlight_on })
}

#[tauri::command]
pub fn get_flashlight_state(state: State<AppState>) -> FlashlightState {
    let on = state.flashlight_on.lock().map(|s| *s).unwrap_or(false);
    FlashlightState { on }
}

pub(crate) fn turn_on_flashlight_internal(window: &Window) -> Result<(), String> {
    brightness::save_current_brightness();
    brightness::set_max_brightness();

    let _ = window.set_fullscreen(true);
    let _ = window.set_decorations(false);
    let _ = window.set_always_on_top(true);

    Ok(())
}

pub(crate) fn turn_off_flashlight_internal(window: &Window) -> Result<(), String> {
    brightness::restore_brightness();

    let _ = window.set_fullscreen(false);
    let _ = window.set_decorations(true);
    let _ = window.set_always_on_top(false);

    Ok(())
}

#[tauri::command]
pub fn emergency_exit(app: AppHandle, window: Window) {
    let state: State<AppState> = app.state();
    if let Ok(mut flashlight_on) = state.flashlight_on.lock() {
        if *flashlight_on {
            brightness::restore_brightness();
            let _ = window.set_fullscreen(false);
            let _ = window.set_decorations(true);
            let _ = window.set_always_on_top(false);
            *flashlight_on = false;
        }
    }
    let _ = window.emit("flashlight-changed", false);
    let _ = window.close();
}
