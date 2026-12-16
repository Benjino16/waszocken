import { Check, Plus } from "lucide-react";

interface Props {
  owned: boolean;
  onToggle: () => void;
}

export function OwnToggle({ owned, onToggle }: Props) {
  return (
    <button
      type="button"
      aria-pressed={owned}
      onClick={onToggle}
      className={`inline-flex h-9 items-center gap-1.5 rounded-xl border px-3 text-sm font-medium transition-colors ${
        owned
          ? "border-transparent bg-accent text-accent-fg"
          : "border-line text-muted hover:border-accent hover:text-fg"
      }`}
    >
      {owned ? <Check aria-hidden className="size-4" /> : <Plus aria-hidden className="size-4" />}
      I have it
    </button>
  );
}
