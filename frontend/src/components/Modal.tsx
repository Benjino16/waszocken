import { X } from "lucide-react";
import type { ReactNode } from "react";
import { useModalDialog } from "../hooks/useModalDialog";

interface Props {
  open: boolean;
  title: string;
  onClose: () => void;
  /** More room on larger screens, e.g. for settings. */
  wide?: boolean;
  children: ReactNode;
}

/** Bottom sheet on phones, centered dialog on larger screens. */
export function Modal({ open, title, onClose, wide = false, children }: Props) {
  const ref = useModalDialog(open);

  return (
    // Clicks on the backdrop close the dialog; keyboard users have Escape,
    // which <dialog> handles itself.
    // eslint-disable-next-line jsx-a11y/click-events-have-key-events, jsx-a11y/no-noninteractive-element-interactions
    <dialog
      ref={ref}
      aria-label={title}
      onClose={onClose}
      onClick={(e) => {
        // A click on the dialog element itself is a click on the backdrop.
        if (e.target === e.currentTarget) onClose();
      }}
      className={`m-0 mt-auto max-h-[92dvh] w-full max-w-none overflow-y-auto rounded-t-2xl border border-line bg-surface p-0 text-fg shadow-xl backdrop:bg-black/40 backdrop:backdrop-blur-sm sm:m-auto sm:rounded-2xl ${wide ? "sm:max-w-lg" : "sm:max-w-md"}`}
    >
      <div className="flex flex-col gap-4 p-5 pb-[max(1.25rem,env(safe-area-inset-bottom))] sm:p-6">
        <div className="flex items-center justify-between gap-2">
          <h2 className="text-lg font-semibold">{title}</h2>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="-m-1.5 grid size-9 place-items-center rounded-lg text-subtle hover:bg-surface-muted hover:text-fg"
          >
            <X aria-hidden className="size-5" />
          </button>
        </div>
        {children}
      </div>
    </dialog>
  );
}
