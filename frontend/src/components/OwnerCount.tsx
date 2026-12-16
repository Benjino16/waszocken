import { Users } from "lucide-react";

interface Props {
  owned: number;
  total: number;
  /** Shown on hover. */
  ownerNames: string[];
}

export function OwnerCount({ owned, total, ownerNames }: Props) {
  return (
    <span
      className="inline-flex items-center gap-1 text-sm whitespace-nowrap text-muted tabular-nums"
      title={ownerNames.length ? ownerNames.join(", ") : undefined}
    >
      <Users aria-hidden className="size-3.5" />
      {owned}/{total} own it
    </span>
  );
}
