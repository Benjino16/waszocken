import { ListOrdered } from "lucide-react";

/** Floating button that opens the list overview on smaller screens. */
export function OverviewButton({ onClick }: { onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label="Show overview"
      title="Overview"
      className="fixed right-4 bottom-[max(1rem,env(safe-area-inset-bottom))] z-20 grid size-12 place-items-center rounded-full bg-accent text-accent-fg shadow-lg transition-colors hover:bg-accent-hover lg:hidden"
    >
      <ListOrdered aria-hidden className="size-5" />
    </button>
  );
}
