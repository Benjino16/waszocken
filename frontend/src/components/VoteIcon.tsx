import { ThumbsDown, ThumbsUp } from "lucide-react";
import type { VoteValue } from "../types";

/** Filled thumbs down, thumbs up, or two thumbs up for a super like. */
export function VoteIcon({
  value,
  className = "size-[18px]",
}: {
  value: VoteValue;
  className?: string;
}) {
  if (value === -1) return <ThumbsDown aria-hidden fill="currentColor" className={className} />;
  if (value === 1) return <ThumbsUp aria-hidden fill="currentColor" className={className} />;
  // The right thumb is darkened and sits behind the left one so the overlapping filled shapes stay apart.
  return (
    <span aria-hidden className="isolate inline-flex -space-x-2.5">
      <ThumbsUp fill="currentColor" className={`${className} relative z-10`} />
      <ThumbsUp fill="currentColor" className={`${className} -translate-y-0.5 brightness-50`} />
    </span>
  );
}
