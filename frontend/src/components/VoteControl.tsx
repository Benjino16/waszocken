import type { VoteValue } from "../types";
import { VoteIcon } from "./VoteIcon";

interface Props {
  value: VoteValue | null;
  /** Votes are frozen once a game has been played. */
  disabled?: boolean;
  /** Tapping the active option sets the vote back to neutral (null). */
  onChange: (value: VoteValue | null) => void;
}

const OPTIONS: { value: VoteValue; label: string; active: string }[] = [
  { value: -1, label: "Thumbs down", active: "bg-negative-soft text-negative" },
  { value: 1, label: "Thumbs up", active: "bg-accent-soft text-accent" },
  { value: 2, label: "Double thumbs up", active: "bg-positive-soft text-positive" },
];

export function VoteControl({ value, disabled = false, onChange }: Props) {
  return (
    <div
      role="group"
      aria-label="Your vote"
      className="flex shrink-0 rounded-xl bg-surface-muted p-0.5"
    >
      {OPTIONS.map((option) => {
        const active = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            aria-label={option.label}
            aria-pressed={active}
            title={option.label}
            disabled={disabled}
            onClick={() => onChange(active ? null : option.value)}
            className={`grid h-9 min-w-11 place-items-center rounded-[10px] px-2.5 transition-colors disabled:cursor-not-allowed ${
              active
                ? `${option.active} shadow-card`
                : "text-subtle enabled:hover:text-fg disabled:opacity-50"
            }`}
          >
            <VoteIcon value={option.value} />
          </button>
        );
      })}
    </div>
  );
}
