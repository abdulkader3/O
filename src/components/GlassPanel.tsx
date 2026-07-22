import { ReactNode } from "react";

interface GlassPanelProps {
  children: ReactNode;
  className?: string;
}

export function GlassPanel({ children, className = "" }: GlassPanelProps) {
  return (
    <div
      className={`
        bg-glass backdrop-blur-xl border border-glass-border rounded-2xl
        ${className}
      `}
    >
      {children}
    </div>
  );
}
