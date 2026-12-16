import { Gamepad2 } from "lucide-react";

interface Props {
  large?: boolean;
  /** Only the icon, e.g. in the list header. */
  iconOnly?: boolean;
}

export function Logo({ large = false, iconOnly = false }: Props) {
  return (
    <span className="inline-flex items-center gap-2 font-semibold tracking-tight">
      <span
        className={`grid place-items-center rounded-xl bg-accent text-accent-fg ${large ? "size-11" : "size-8"}`}
      >
        <Gamepad2 aria-hidden className={large ? "size-6" : "size-[18px]"} />
      </span>
      {!iconOnly && <span className={large ? "text-2xl" : "text-base"}>Waszocken</span>}
    </span>
  );
}
