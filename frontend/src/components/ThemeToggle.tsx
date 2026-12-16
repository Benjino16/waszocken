import type { ThemeState } from "../types";
import { themeDisplay } from "./themeDisplay";

interface Props {
  theme: ThemeState;
  onStep: () => void;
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
