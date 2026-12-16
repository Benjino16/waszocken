import { initials } from "../lib/format";

export function Avatar({
  name,
  className = "size-8 text-xs",
}: {
  name: string;
  className?: string;
}) {
  return (
    <span
      aria-hidden
      className={`grid shrink-0 place-items-center rounded-full bg-accent-soft font-semibold text-accent ${className}`}
    >
      {initials(name)}
    </span>
  );
}
