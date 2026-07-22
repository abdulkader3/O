use crate::commands::AppState;
use log::info;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime,
};

pub fn create_tray<R: Runtime>(app: &AppHandle<R>) -> Result<(), Box<dyn std::error::Error>> {
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    let turn_on = MenuItem::with_id(app, "turn_on", "Turn On", true, None::<&str>)?;
    let turn_off = MenuItem::with_id(app, "turn_off", "Turn Off", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&open, &turn_on, &turn_off, &quit])?;

    let icon_bytes = include_bytes!("../icons/32x32.png");
    let icon_pixels = match image::load_from_memory(icon_bytes) {
        Ok(img) => img.to_rgba8().into_raw(),
        Err(_) => vec![0u8; 32 * 32 * 4],
    };
    let icon = Image::new_owned(icon_pixels, 32, 32);

    TrayIconBuilder::with_id("main-tray")
        .icon(icon)
        .menu(&menu)
        .tooltip("Screen Flashlight")
        .on_menu_event(move |app, event| {
            let id = event.id.as_ref();
            match id {
                "open" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "turn_on" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _flashlight_on = {
                            let state = app.state::<AppState>();
                            let mut guard = match state.flashlight_on.lock() {
                                Ok(g) => g,
                                Err(_) => return,
                            };
                            if *guard {
                                return;
                            }
                            *guard = true;
                            true
                        };
                        let _ = window.set_fullscreen(true);
                        let _ = window.set_decorations(false);
                        let _ = window.set_always_on_top(true);
                        crate::brightness::restore_brightness();
                        crate::brightness::set_max_brightness();
                        let _ = window.emit("flashlight-changed", true);
                    }
                }
                "turn_off" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let was_on = {
                            let state = app.state::<AppState>();
                            let mut guard = match state.flashlight_on.lock() {
                                Ok(g) => g,
                                Err(_) => return,
                            };
                            let was = *guard;
                            *guard = false;
                            was
                        };
                        if was_on {
                            crate::brightness::restore_brightness();
                            let _ = window.set_fullscreen(false);
                            let _ = window.set_decorations(true);
                            let _ = window.set_always_on_top(false);
                            let _ = window.emit("flashlight-changed", false);
                        }
                    }
                }
                "quit" => {
                    info!("Quitting via tray menu");
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::DoubleClick { .. } = event {
                if let Some(window) = tray.app_handle().get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}
