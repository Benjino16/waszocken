import { Monitor, Moon, Sun } from "lucide-react";
import type { ThemeState } from "../types";

interface Props {
  theme: ThemeState;
  onStep: () => void;
}

/** Icon and wording for the current theme, shared with the header menu. */
export function themeDisplay(theme: ThemeState) {
  const Icon = theme.mode === "system" ? Monitor : theme.mode === "dark" ? Moon : Sun;
  const label = theme.mode === "system" ? `system (${theme.theme})` : theme.mode;
  return { Icon, label };
}

/** Shows the current theme; each click moves on (system → other → picked → system). */
export function ThemeToggle({ theme, onStep }: Props) {
  const { Icon, label } = themeDisplay(theme);
  return (
    <button
      type="button"
      onClick={onStep}
      aria-label={`Theme: ${label}. Click to change.`}
      title={`Theme: ${label}`}
      className="grid size-9 shrink-0 place-items-center rounded-xl text-muted hover:bg-surface-muted hover:text-fg"
    >
      <Icon aria-hidden className="size-[18px]" />
    </button>
  );
}
