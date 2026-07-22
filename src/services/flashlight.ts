import { invoke } from "@tauri-apps/api/core";

export interface BrightnessInfo {
  current: number | null;
  supported: boolean;
  message: string;
}

export interface FlashlightState {
  on: boolean;
}

export interface AppSettings {
  start_with_windows: boolean;
  always_on_top: boolean;
  remember_last_state: boolean;
  default_brightness: number;
  auto_hide_cursor: boolean;
  flashlight_enabled_last: boolean;
}

export async function getBrightnessInfo(): Promise<BrightnessInfo> {
  return invoke<BrightnessInfo>("get_brightness_info");
}

export async function setBrightness(percent: number): Promise<void> {
  return invoke<void>("set_brightness", { percent });
}

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function updateSettings(settings: AppSettings): Promise<void> {
  return invoke<void>("update_settings", { newSettings: settings });
}

export async function setStartupSetting(enabled: boolean): Promise<void> {
  return invoke<void>("set_startup_setting", { enabled });
}

export async function toggleFlashlight(): Promise<FlashlightState> {
  return invoke<FlashlightState>("toggle_flashlight");
}

export async function flashlightOn(): Promise<FlashlightState> {
  return invoke<FlashlightState>("flashlight_on_cmd");
}

export async function flashlightOff(): Promise<FlashlightState> {
  return invoke<FlashlightState>("flashlight_off_cmd");
}

export async function getFlashlightState(): Promise<FlashlightState> {
  return invoke<FlashlightState>("get_flashlight_state");
}

export async function emergencyExit(): Promise<void> {
  return invoke<void>("emergency_exit");
}
