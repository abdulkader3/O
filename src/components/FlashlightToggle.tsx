import { motion } from "framer-motion";

interface FlashlightToggleProps {
  isOn: boolean;
  onToggle: () => void;
  disabled?: boolean;
}

export function FlashlightToggle({ isOn, onToggle, disabled }: FlashlightToggleProps) {
  return (
    <motion.button
      onClick={onToggle}
      disabled={disabled}
      className={`
        relative w-40 h-40 rounded-full cursor-pointer select-none
        flex items-center justify-center
        transition-all duration-300
        ${disabled ? "opacity-50 cursor-not-allowed" : ""}
      `}
      whileTap={{ scale: 0.95 }}
      whileHover={{ scale: disabled ? 1 : 1.02 }}
    >
      <motion.div
        className={`
          absolute inset-0 rounded-full
          transition-colors duration-300
          ${isOn
            ? "bg-accent shadow-[0_0_40px_rgba(56,189,248,0.5),0_0_80px_rgba(56,189,248,0.25)]"
            : "bg-surface-light border border-glass-border shadow-lg"
          }
        `}
        animate={{
          boxShadow: isOn
            ? [
                "0 0 40px rgba(56,189,248,0.5), 0 0 80px rgba(56,189,248,0.25)",
                "0 0 60px rgba(56,189,248,0.6), 0 0 120px rgba(56,189,248,0.3)",
                "0 0 40px rgba(56,189,248,0.5), 0 0 80px rgba(56,189,248,0.25)",
              ]
            : "0 0 0px rgba(56,189,248,0), 0 0 0px rgba(56,189,248,0)",
        }}
        transition={{
          duration: 2,
          repeat: isOn ? Infinity : 0,
          ease: "easeInOut",
        }}
      />

      <motion.div
        className="relative z-10 flex flex-col items-center"
        animate={{ scale: isOn ? 1.1 : 1 }}
        transition={{ duration: 0.25 }}
      >
        {isOn ? (
          <svg className="w-16 h-16 text-white" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M9 18h6" />
            <path d="M10 22h4" />
            <path d="M15.09 14c.18-.98.65-1.74 1.41-2.5A4.65 4.65 0 0 0 18 8 6 6 0 0 0 6 8c0 1 .23 2.23 1.5 3.5A4.61 4.61 0 0 1 8.91 14" />
          </svg>
        ) : (
          <svg className="w-16 h-16 text-accent" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M9 18h6" />
            <path d="M10 22h4" />
            <path d="M15.09 14c.18-.98.65-1.74 1.41-2.5A4.65 4.65 0 0 0 18 8 6 6 0 0 0 6 8c0 1 .23 2.23 1.5 3.5A4.61 4.61 0 0 1 8.91 14" />
            <line x1="1" y1="1" x2="23" y2="23" />
          </svg>
        )}
      </motion.div>
    </motion.button>
  );
}
