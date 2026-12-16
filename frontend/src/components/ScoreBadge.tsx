export function ScoreBadge({ score }: { score: number }) {
  const tone =
    score > 0
      ? "bg-positive-soft text-positive"
      : score < 0
        ? "bg-negative-soft text-negative"
        : "bg-surface-muted text-muted";
  return (
    <div
      className={`flex w-11 shrink-0 flex-col items-center justify-center rounded-xl py-1.5 sm:w-12 ${tone}`}
      title="Group score"
    >
      <span className="text-lg leading-none font-bold tabular-nums">
        {score > 0 ? `+${score}` : score}
      </span>
      <span className="mt-0.5 text-[10px] font-medium tracking-wide uppercase opacity-80">
        Score
      </span>
    </div>
  );
}
