# Build Guide

## Prerequisites

### Required Software

- **Rust** — Install via [rustup.rs](https://rustup.rs/)
  ```bash
  rustup default stable-x86_64-pc-windows-msvc
  ```

- **Node.js** v18+ — [Download](https://nodejs.org/)

- **Visual Studio Build Tools 2022** with C++ workload
  ```bash
  winget install Microsoft.VisualStudio.2022.BuildTools
  ```
  Then open "Visual Studio Installer", find Build Tools, and add the "Desktop development with C++" workload.

- **WebView2** — Pre-installed on Windows 10 (April 2018 update+) and Windows 11

### Verify Installation

```bash
rustc --version
cargo --version
node --version
npm --version
```

## Build Steps

### 1. Clone & Install Dependencies

```bash
git clone <repository-url>
cd screen-flashlight
npm install
```

### 2. Development Build

Run the application in development mode with hot-reload:

```bash
npm run tauri dev
```

### 3. Production Build

Build the optimized MSI installer:

```bash
npm run tauri build
```

The MSI installer will be created at:
```
src-tauri/target/release/bundle/msi/Screen Flashlight_1.0.0_x64_en-US.msi
```

### 4. Debug Build with Installer

```bash
npm run tauri build --debug
```

Debug installer at:
```
src-tauri/target/debug/bundle/msi/Screen Flashlight_1.0.0_x64_en-US.msi
```

## Environment Variables

For development, the following environment variables should be configured:

- `TAURI_DEV_HOST` — Set to use a specific host for dev server (optional)

## Project Structure

```
screen-flashlight/
├── src/                    # React frontend
│   ├── components/         # UI components
│   ├── hooks/              # React hooks
│   ├── pages/              # Page components
│   └── services/           # Tauri API wrappers
├── src-tauri/              # Rust backend
│   ├── src/                # Rust source
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── brightness.rs
│   │   ├── settings.rs
│   │   └── tray.rs
│   ├── Cargo.toml          # Rust dependencies
│   ├── tauri.conf.json     # Tauri configuration
│   └── icons/              # Application icons
├── package.json            # Node dependencies
├── vite.config.ts          # Vite configuration
└── tsconfig.json           # TypeScript configuration
```

## Troubleshooting

### Linker Error: `link.exe` not found

Ensure Visual Studio Build Tools with C++ workload is installed and the environment is set up:

```bash
# Check link.exe location
dir "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\*\bin\Hostx64\x64\link.exe"
```

### WMI Brightness Control Not Working

If the brightness slider doesn't work, ensure:
- Your display driver supports WMI brightness control
- You're running the application with appropriate permissions
- For external monitors, DDC/CI must be enabled in the monitor's OSD settings

### MSI Build Fails

Ensure WiX Toolset is available. Tauri automatically downloads it, but internet connection is required for the first build.
