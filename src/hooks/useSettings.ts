import { useState, useEffect, useCallback } from "react";
import {
  getSettings,
  updateSettings,
  AppSettings,
} from "../services/flashlight";

export function useSettings() {
  const [settings, setSettings] = useState<AppSettings>({
    start_with_windows: false,
    always_on_top: false,
    remember_last_state: false,
    default_brightness: 100,
    auto_hide_cursor: true,
    flashlight_enabled_last: false,
  });
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    getSettings()
      .then(setSettings)
      .catch(() => {})
      .finally(() => setLoading(false));
  }, []);

  const save = useCallback(async (newSettings: AppSettings) => {
    await updateSettings(newSettings);
    setSettings(newSettings);
  }, []);

  const update = useCallback(
    (partial: Partial<AppSettings>) => {
      const updated = { ...settings, ...partial };
      setSettings(updated);
      save(updated).catch(() => {});
    },
    [settings, save]
  );

  return {
    settings,
    loading,
    update,
    save,
  };
}
