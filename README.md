# Screen Flashlight

> Turn your Windows screen into a flashlight — instantly.

A lightweight, production-quality Windows desktop application built with **Tauri v2**, **React**, **TypeScript**, and **Rust**.

![MIT License](https://img.shields.io/badge/license-MIT-blue)
![Tauri v2](https://img.shields.io/badge/Tauri-2.x-purple)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-brightgreen)

## Features

- **Instant fullscreen white light** — makes your entire screen a bright white flashlight
- **Native brightness control** — sets your display to maximum brightness automatically
- **State restoration** — remembers and restores your previous brightness and window state
- **System tray integration** — quick access from the notification area
- **Global hotkeys** — `Ctrl+Shift+F` to toggle, `ESC` to exit
- **Emergency exit** — `Ctrl+Shift+Q` to immediately exit flashlight mode
- **Settings persistence** — remembers your preferences across sessions
- **Startup with Windows** — optional auto-start configuration
- **No internet access** — 100% offline, no telemetry, no tracking
- **Customizable** — configurable default brightness, always-on-top, cursor auto-hide

## Installation

### From MSI Installer

1. Download the latest `Screen Flashlight_1.0.0_x64_en-US.msi` from [releases](#)
2. Run the installer
3. Launch from Start Menu or desktop shortcut

### From Source

See [BUILD.md](./BUILD.md) for build instructions.

## Usage

### Basic Controls

| Action | Method |
|--------|--------|
| Toggle flashlight | Click the power button or press `Ctrl+Shift+F` |
| Exit flashlight | Press `ESC` |
| Emergency exit | Press `Ctrl+Shift+Q` |
| Open settings | Click the gear icon |
| Quit app | Right-click tray icon → Quit |

### System Tray

- Right-click the tray icon for quick actions (Turn On / Turn Off / Open / Quit)
- Double-click the tray icon to open the main window

### Settings

- **Start with Windows** — automatically launch on login
- **Always stay on top** — keep the window above others
- **Remember last state** — restore previous flashlight state on launch
- **Auto hide cursor** — hide mouse cursor after 2 seconds in flashlight mode
- **Default brightness** — set brightness level (50–100%) when activating

## Architecture

```
src/                    # Frontend (React + TypeScript)
├── components/         # Reusable UI components
│   ├── FlashlightToggle.tsx    # Main toggle button
│   ├── StatusDisplay.tsx       # Status indicator
│   ├── GlassPanel.tsx          # Glassmorphism container
│   └── SettingsPanel.tsx       # Settings controls
├── hooks/              # React hooks
│   ├── useFlashlight.ts        # Flashlight state management
│   └── useSettings.ts          # Settings state management
├── pages/              # Page components
│   ├── HomePage.tsx            # Main page
│   └── FlashlightView.tsx      # Fullscreen overlay
├── services/           # Tauri command wrappers
│   └── flashlight.ts           # API service layer
├── App.tsx             # Root component
├── main.tsx            # Entry point
└── index.css           # Tailwind CSS styles

src-tauri/src/          # Backend (Rust)
├── main.rs             # Entry point
├── lib.rs              # Tauri app setup
├── commands.rs         # Tauri commands
├── brightness.rs       # Brightness control (WMI + DDC/CI)
├── settings.rs         # Settings persistence
└── tray.rs             # System tray setup
```

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Frontend | React 19, TypeScript, Tailwind CSS, Framer Motion |
| Backend | Rust, Tauri v2 |
| Native APIs | Windows WMI, DDC/CI Monitor Configuration |
| Packaging | MSI Installer (WiX) |

## Brightness Control

The application uses a multi-strategy approach:

1. **WMI** (Windows Management Instrumentation) — primary method for laptop displays
2. **DDC/CI** (Display Data Channel Command Interface) — for external monitors

If brightness control is unavailable, the app continues to function as a white flashlight without crashing.

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+Shift+F` | Toggle flashlight |
| `ESC` | Exit flashlight mode |
| `Ctrl+Shift+Q` | Emergency exit (quit app) |
| `F11` | Toggle fullscreen |

## Development

### Prerequisites

- [Rust](https://rustup.rs/) (MSVC toolchain)
- [Node.js](https://nodejs.org/) v18+
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio-2022) with C++ workload

### Quick Start

```bash
# Clone the repository
git clone <repo-url>
cd screen-flashlight

# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Security

- **No telemetry** — the application never phones home
- **No internet access** — fully offline operation
- **No analytics** — zero tracking
- **No data collection** — your privacy is respected

## License

MIT

## Acknowledgments

Built with [Tauri](https://tauri.app/), [React](https://react.dev/), and [Rust](https://www.rust-lang.org/).
