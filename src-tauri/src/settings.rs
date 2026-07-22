use log::{error, info};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub start_with_windows: bool,
    pub always_on_top: bool,
    pub remember_last_state: bool,
    pub default_brightness: u32,
    pub auto_hide_cursor: bool,
    pub flashlight_enabled_last: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            always_on_top: false,
            remember_last_state: false,
            default_brightness: 100,
            auto_hide_cursor: true,
            flashlight_enabled_last: false,
        }
    }
}

static SETTINGS: Mutex<Option<AppSettings>> = Mutex::new(None);

fn settings_path() -> PathBuf {
    let mut path = std::env::current_exe()
        .unwrap_or_default()
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_path_buf();
    path.push("settings.json");
    path
}

pub fn load_settings() -> AppSettings {
    if let Ok(settings) = SETTINGS.lock() {
        if let Some(ref s) = *settings {
            return s.clone();
        }
    }

    let path = settings_path();
    let settings = match fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<AppSettings>(&content) {
            Ok(s) => {
                info!("Settings loaded from {:?}", path);
                s
            }
            Err(e) => {
                error!("Failed to parse settings: {}", e);
                AppSettings::default()
            }
        },
        Err(_) => {
            info!("No settings file found, using defaults");
            AppSettings::default()
        }
    };

    if let Ok(mut s) = SETTINGS.lock() {
        *s = Some(settings.clone());
    }

    settings
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    let content = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(&path, &content).map_err(|e| e.to_string())?;

    if let Ok(mut s) = SETTINGS.lock() {
        *s = Some(settings.clone());
    }

    info!("Settings saved to {:?}", path);
    Ok(())
}

pub fn get_startup_shortcut_path() -> PathBuf {
    let startup_folder = std::env::var("APPDATA")
        .unwrap_or_else(|_| r"C:\Users\Default\AppData\Roaming".to_string());
    let mut path = PathBuf::from(startup_folder);
    path.push(r"Microsoft\Windows\Start Menu\Programs\Startup");
    path.push("Screen Flashlight.lnk");
    path
}

pub fn set_startup(enabled: bool) -> Result<(), String> {
    let shortcut_path = get_startup_shortcut_path();

    if enabled {
        let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
        create_shortcut(&exe_path, &shortcut_path)?;
        info!("Added to startup: {:?}", shortcut_path);
    } else {
        if shortcut_path.exists() {
            fs::remove_file(&shortcut_path).map_err(|e| e.to_string())?;
            info!("Removed from startup: {:?}", shortcut_path);
        }
    }

    Ok(())
}

fn create_shortcut(exe_path: &std::path::Path, shortcut_path: &std::path::Path) -> Result<(), String> {
    let script = format!(
        r#"
$WScriptShell = New-Object -ComObject WScript.Shell
$Shortcut = $WScriptShell.CreateShortcut('{}')
$Shortcut.TargetPath = '{}'
$Shortcut.WorkingDirectory = '{}'
$Shortcut.Description = 'Screen Flashlight'
$Shortcut.Save()
"#,
        shortcut_path.display().to_string().replace("'", "''"),
        exe_path.display().to_string().replace("'", "''"),
        exe_path.parent().unwrap_or(std::path::Path::new(".")).display().to_string().replace("'", "''"),
    );

    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .map_err(|e| format!("Failed to create shortcut: {}", e))?;

    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("Failed to create shortcut: {}", stderr))
    }
}

