import { motion, AnimatePresence } from "framer-motion";

interface StatusDisplayProps {
  isOn: boolean;
  brightness: string;
}

export function StatusDisplay({ isOn, brightness }: StatusDisplayProps) {
  return (
    <div className="flex flex-col items-center gap-2">
      <AnimatePresence mode="wait">
        <motion.div
          key={isOn ? "on" : "off"}
          initial={{ opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 10 }}
          transition={{ duration: 0.2 }}
          className="flex flex-col items-center"
        >
          <span
            className={`text-sm font-medium tracking-widest uppercase ${
              isOn ? "text-accent" : "text-text-secondary"
            }`}
          >
            {isOn ? "ON" : "OFF"}
          </span>
          <span className="text-xs text-text-secondary mt-1">{brightness}</span>
        </motion.div>
      </AnimatePresence>
    </div>
  );
}
