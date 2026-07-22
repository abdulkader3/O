import { GlassPanel } from "./GlassPanel";
import { AppSettings } from "../services/flashlight";

interface SettingsPanelProps {
  settings: AppSettings;
  onUpdate: (partial: Partial<AppSettings>) => void;
  brightnessMessage: string;
}

export function SettingsPanel({
  settings,
  onUpdate,
  brightnessMessage,
}: SettingsPanelProps) {
  return (
    <GlassPanel className="w-full p-5 space-y-5">
      <h2 className="text-sm font-semibold text-text-secondary tracking-wider uppercase">
        Settings
      </h2>

      <div className="space-y-4">
        <ToggleRow
          label="Start with Windows"
          checked={settings.start_with_windows}
          onChange={(v) => onUpdate({ start_with_windows: v })}
        />
        <ToggleRow
          label="Always stay on top"
          checked={settings.always_on_top}
          onChange={(v) => onUpdate({ always_on_top: v })}
        />
        <ToggleRow
          label="Remember last state"
          checked={settings.remember_last_state}
          onChange={(v) => onUpdate({ remember_last_state: v })}
        />
        <ToggleRow
          label="Auto hide cursor"
          checked={settings.auto_hide_cursor}
          onChange={(v) => onUpdate({ auto_hide_cursor: v })}
        />
      </div>

      <div className="space-y-2">
        <label className="block text-xs text-text-secondary">
          Default Brightness: {settings.default_brightness}%
        </label>
        <input
          type="range"
          min={50}
          max={100}
          value={settings.default_brightness}
          onChange={(e) =>
            onUpdate({ default_brightness: parseInt(e.target.value) })
          }
          className="w-full h-1.5 bg-surface-light rounded-full appearance-none cursor-pointer
            accent-accent
            [&::-webkit-slider-thumb]:appearance-none
            [&::-webkit-slider-thumb]:w-4
            [&::-webkit-slider-thumb]:h-4
            [&::-webkit-slider-thumb]:rounded-full
            [&::-webkit-slider-thumb]:bg-accent
            [&::-webkit-slider-thumb]:shadow-lg
            [&::-webkit-slider-thumb]:cursor-pointer"
        />
      </div>

      <div className="pt-2 border-t border-glass-border">
        <p className="text-xs text-text-secondary">{brightnessMessage}</p>
      </div>
    </GlassPanel>
  );
}

interface ToggleRowProps {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

function ToggleRow({ label, checked, onChange }: ToggleRowProps) {
  return (
    <label className="flex items-center justify-between cursor-pointer group">
      <span className="text-sm text-text-primary group-hover:text-white transition-colors">
        {label}
      </span>
      <div className="relative">
        <input
          type="checkbox"
          checked={checked}
          onChange={(e) => onChange(e.target.checked)}
          className="sr-only"
        />
        <div
          className={`w-10 h-5 rounded-full transition-colors duration-200 ${
            checked ? "bg-accent" : "bg-surface-light"
          }`}
        >
          <div
            className={`w-4 h-4 rounded-full bg-white shadow-md transition-transform duration-200 ${
              checked ? "translate-x-5" : "translate-x-0.5"
            } mt-0.5`}
          />
        </div>
      </div>
    </label>
  );
}
