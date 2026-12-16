import { Users } from "lucide-react";
import { useId } from "react";

interface Props {
  owned: number;
  total: number;
  /** Shown on hover, or on tap/focus where there is no hover. */
  ownerNames: string[];
}

export function OwnerCount({ owned, total, ownerNames }: Props) {
  const tooltipId = useId();
  const hasOwners = ownerNames.length > 0;
  return (
    <span
      className="group relative inline-flex items-center gap-1 rounded text-sm whitespace-nowrap text-muted tabular-nums"
      // Focusable so keyboard and touch users can open the owners tooltip.
      // eslint-disable-next-line jsx-a11y/no-noninteractive-tabindex
      tabIndex={hasOwners ? 0 : undefined}
      aria-describedby={hasOwners ? tooltipId : undefined}
    >
      <Users aria-hidden className="size-3.5" />
      {owned}/{total} own it
      {hasOwners && (
        // Below the count, inside the card, which clips what sticks out.
        <span
          id={tooltipId}
          role="tooltip"
          className="pointer-events-none invisible absolute top-full right-0 z-20 mt-1.5 w-max max-w-56 rounded-lg border border-line bg-surface px-2.5 py-1.5 text-xs whitespace-normal text-fg opacity-0 shadow-card transition-opacity group-hover:visible group-hover:opacity-100 group-focus:visible group-focus:opacity-100"
        >
          {ownerNames.join(", ")}
        </span>
      )}
    </span>
  );
}
