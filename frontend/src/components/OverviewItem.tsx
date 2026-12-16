interface Props {
  title: string;
  /** Position in the ranking; played games have none. */
  rank?: number;
  score: number;
  onSelect: () => void;
}

export function OverviewItem({ title, rank, score, onSelect }: Props) {
  const tone = score > 0 ? "text-positive" : score < 0 ? "text-negative" : "text-subtle";
  return (
    <li>
      <button
        type="button"
        onClick={onSelect}
        className="flex w-full items-center gap-2.5 rounded-lg py-1.5 pr-2 pl-2.5 text-left text-sm text-muted transition-colors hover:bg-surface-muted hover:text-fg"
      >
        {rank !== undefined && (
          <span className="w-5 shrink-0 text-right text-xs text-subtle tabular-nums">{rank}</span>
        )}
        <span className="min-w-0 flex-1 truncate">{title}</span>
        <span className={`shrink-0 text-xs font-semibold tabular-nums ${tone}`}>
          {score > 0 ? `+${score}` : score}
        </span>
      </button>
    </li>
  );
}
