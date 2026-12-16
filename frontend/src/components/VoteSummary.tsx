import type { VoteGroup, VoteValue } from "../types";
import { VoteIcon } from "./VoteIcon";

interface Props {
  groups: VoteGroup[];
  className?: string;
}

const TONE: Record<VoteValue, string> = {
  2: "text-accent",
  1: "text-positive",
  [-1]: "text-negative",
};

const LABEL: Record<VoteValue, string> = {
  2: "Double thumbs up",
  1: "Thumbs up",
  [-1]: "Thumbs down",
};

/** Who voted how, e.g. "👍👍 You, Anna · 👍 Ben". */
export function VoteSummary({ groups, className = "" }: Props) {
  return (
    <p className={`flex flex-wrap items-center gap-x-3 gap-y-1 text-sm leading-tight ${className}`}>
      {groups.length === 0 && <span className="text-subtle">No votes yet</span>}
      {groups.map((group) => (
        <span key={group.value} className="inline-flex min-w-0 items-center gap-1.5">
          <span className={`shrink-0 ${TONE[group.value]}`} title={LABEL[group.value]}>
            <VoteIcon value={group.value} className="size-3.5" />
            <span className="sr-only">{LABEL[group.value]}:</span>
          </span>
          <span className="text-fg">{group.names.join(", ")}</span>
        </span>
      ))}
    </p>
  );
}
