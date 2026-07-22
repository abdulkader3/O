import { motion } from "framer-motion";
import { FlashlightToggle } from "../components/FlashlightToggle";
import { StatusDisplay } from "../components/StatusDisplay";
import { GlassPanel } from "../components/GlassPanel";
import { SettingsPanel } from "../components/SettingsPanel";
import { useSettings } from "../hooks/useSettings";
import { BrightnessInfo } from "../services/flashlight";

interface HomePageProps {
  onNavigate: (page: "home" | "settings") => void;
  isOn: boolean;
  brightnessInfo: BrightnessInfo;
  onToggle: () => void;
}

export function HomePage({ onNavigate, isOn, brightnessInfo, onToggle }: HomePageProps) {
  const { settings, update } = useSettings();

  return (
    <div className="h-full flex flex-col items-center justify-center p-6 gap-6">
      <motion.div
        initial={{ opacity: 0, y: -20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4, ease: "easeOut" }}
        className="flex flex-col items-center"
      >
        <h1 className="text-xl font-bold text-white tracking-tight">
          Screen Flashlight
        </h1>
      </motion.div>

      <motion.div
        initial={{ opacity: 0, scale: 0.9 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{ duration: 0.4, delay: 0.1, ease: "easeOut" }}
        className="flex flex-col items-center gap-4"
      >
        <FlashlightToggle isOn={isOn} onToggle={onToggle} />
        <StatusDisplay
          isOn={isOn}
          brightness={brightnessInfo.message || "Checking..."}
        />
      </motion.div>

      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4, delay: 0.2, ease: "easeOut" }}
        className="w-full max-w-sm"
      >
        <GlassPanel className="p-3">
          <button
            onClick={() => onNavigate("settings")}
            className="w-full flex items-center justify-center gap-2 py-2 px-4 text-sm text-text-secondary
              hover:text-white transition-colors rounded-xl hover:bg-glass-hover"
          >
            <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
              <circle cx="12" cy="12" r="3" />
              <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z" />
            </svg>
            Settings
          </button>
        </GlassPanel>
      </motion.div>

      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4, delay: 0.3, ease: "easeOut" }}
        className="w-full max-w-sm"
      >
        <SettingsPanel
          settings={settings}
          onUpdate={update}
          brightnessMessage={brightnessInfo.message}
        />
      </motion.div>

      <div className="text-[10px] text-text-secondary/50 mt-auto">
        Press Ctrl+Shift+F to toggle · ESC to exit
      </div>
    </div>
  );
}
