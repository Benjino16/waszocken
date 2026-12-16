import type { ReactNode } from "react";

interface Props {
  icon: ReactNode;
  label: string;
  hint?: string;
  danger?: boolean;
  onClick: () => void;
}

export function ActionItem({ icon, label, hint, danger = false, onClick }: Props) {
  return (
    <li>
      <button
        type="button"
        onClick={onClick}
        className={`flex w-full items-center gap-3 rounded-xl px-2 py-2.5 text-left hover:bg-surface-muted ${
          danger ? "text-negative" : ""
        }`}
      >
        <span
          className={`grid size-9 shrink-0 place-items-center rounded-lg ${
            danger ? "bg-negative-soft" : "bg-surface-muted text-muted"
          }`}
        >
          {icon}
        </span>
        <span className="min-w-0">
          <span className="block font-medium">{label}</span>
          {hint && <span className="block text-xs text-muted">{hint}</span>}
        </span>
      </button>
    </li>
  );
}
