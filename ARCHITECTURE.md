# Architecture

## Overview

Screen Flashlight is a Windows desktop application that turns your screen into a flashlight. It uses a **Tauri v2** architecture with a **React/TypeScript frontend** and a **Rust backend**.

```
┌─────────────────────────────────────────────────┐
│                  React Frontend                  │
│  ┌──────────┐  ┌──────────┐  ┌──────────────┐  │
│  │ HomePage │  │  Toggle  │  │  Settings    │  │
│  │          │  │  Button  │  │  Panel       │  │
│  └────┬─────┘  └────┬─────┘  └──────┬───────┘  │
│       │              │               │          │
│  ┌────┴──────────────┴───────────────┴───────┐  │
│  │            Services Layer                  │  │
│  │      (Tauri invoke / event bridge)         │  │
│  └────────────────────┬───────────────────────┘  │
└───────────────────────┼──────────────────────────┘
                        │  IPC (invoke / events)
┌───────────────────────┼──────────────────────────┐
│                  Tauri Core (Rust)                │
│  ┌────────────────────┴───────────────────────┐  │
│  │              lib.rs (App Builder)          │  │
│  └──┬──────────┬──────────┬──────────┬────────┘  │
│     │          │          │          │           │
│  ┌──┴──┐  ┌────┴───┐  ┌──┴───┐  ┌───┴────┐     │
│  │Cmd  │  │Bright  │  │Tray  │  │Settings│     │
│  │ctrls│  │ness    │  │Icon  │  │Manager │     │
│  └─────┘  └────────┘  └──────┘  └────────┘     │
│     │          │                                │
│     │     ┌────┴────┐                          │
│     │     │ Windows  │                          │
│     │     │  APIs   │                          │
│     │     │(WMI/DDC)│                          │
│     │     └─────────┘                          │
└─────────────────────────────────────────────────┘
```

## Data Flow

### Flashlight Toggle

```
User clicks button
      │
      ▼
React: invoke("toggle_flashlight")
      │
      ▼
Rust commands::toggle_flashlight()
      │
      ├──► brightness::save_current_brightness()
      │       └──► powershell WMI query
      │
      ├──► brightness::set_max_brightness()
      │       └──► powershell WMI set
      │
      ├──► window.set_fullscreen(true)
      ├──► window.set_decorations(false)
      └──► window.set_always_on_top(true)
      │
      ▼
React: FlashlightView shows white overlay
```

### Emergency Exit

```
User presses ESC
      │
      ▼
Rust: global shortcut handler fires
      │
      ├──► brightness::restore_brightness()
      ├──► window.set_fullscreen(false)
      ├──► window.set_decorations(true)
      ├──► window.set_always_on_top(false)
      └──► event emitted to frontend
      │
      ▼
React: FlashlightView hides overlay
```

## Modules

### Frontend Modules

| Module | Responsibility |
|--------|---------------|
| `App.tsx` | Root component, page routing |
| `pages/HomePage.tsx` | Main UI with toggle and settings |
| `pages/FlashlightView.tsx` | Fullscreen white overlay component |
| `components/FlashlightToggle.tsx` | Animated toggle button |
| `components/StatusDisplay.tsx` | Status text with animations |
| `components/GlassPanel.tsx` | Glassmorphism container |
| `components/SettingsPanel.tsx` | Settings controls |
| `hooks/useFlashlight.ts` | Flashlight state + API bridge |
| `hooks/useSettings.ts` | Settings state + persistence |
| `services/flashlight.ts` | Typed Tauri command wrappers |

### Backend Modules

| Module | Responsibility |
|--------|---------------|
| `main.rs` | Windows subsystem entry point |
| `lib.rs` | Tauri app initialization, plugin registration |
| `commands.rs` | All Tauri commands exposed to frontend |
| `brightness.rs` | Multi-method brightness control |
| `settings.rs` | JSON-based settings persistence |
| `tray.rs` | System tray icon and menu |

## Brightness Control Strategy

The brightness module uses a fallback strategy:

1. **PowerShell/WMI** — queries `WmiMonitorBrightness` class
   - Works on most laptops with modern display drivers
   - Sets brightness via `WmiSetBrightness` method

2. **DDC/CI** — directly calls `dxva2.dll` functions
   - Works on external monitors with DDC/CI enabled
   - Uses `GetMonitorBrightness` / `SetMonitorBrightness`

If all methods fail, the module returns `None` and displays an informative message without crashing.

## Settings Persistence

Settings are stored in `settings.json` alongside the executable:

```json
{
  "start_with_windows": false,
  "always_on_top": false,
  "remember_last_state": false,
  "default_brightness": 100,
  "auto_hide_cursor": true,
  "flashlight_enabled_last": false
}
```

## Security Design

- **No network access**: The application does not make any HTTP requests
- **No telemetry**: No analytics, tracking, or usage data collection
- **No external dependencies**: All native functionality is self-contained
- **Safe failure**: Never panics on brightness API failure
- **Emergency exit**: Always recoverable via keyboard shortcuts

## Performance Targets

- **Startup time**: < 1 second
- **Memory usage**: < 100 MB RAM
- **CPU usage**: < 1% while idle
- **Animations**: 60 FPS
