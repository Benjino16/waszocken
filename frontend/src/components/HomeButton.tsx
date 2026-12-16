import { Logo } from "./Logo";

/** The logo as a way back to the start page (and "Your lists"). */
export function HomeButton({
  onClick,
  iconOnly = false,
}: {
  onClick: () => void;
  iconOnly?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label="Waszocken start page"
      title="Start page"
      className="shrink-0 rounded-xl transition-opacity hover:opacity-80"
    >
      <Logo iconOnly={iconOnly} />
    </button>
  );
}
