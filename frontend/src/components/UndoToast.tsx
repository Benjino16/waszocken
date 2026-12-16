import { X } from "lucide-react";

interface Props {
  message: string;
  onUndo: () => void;
  onDismiss: () => void;
}

export function UndoToast({ message, onUndo, onDismiss }: Props) {
  return (
    <div className="fixed inset-x-0 bottom-0 z-30 mx-auto max-w-2xl px-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
      <div
        role="status"
        className="flex items-center gap-3 rounded-xl bg-fg py-2 pr-2 pl-4 text-sm text-bg shadow-lg"
      >
        <p className="min-w-0 flex-1 truncate">{message}</p>
        <button
          type="button"
          onClick={onUndo}
          className="rounded-lg px-2.5 py-1.5 font-semibold text-accent-soft hover:bg-white/10"
        >
          Undo
        </button>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Close"
          className="grid size-8 place-items-center rounded-lg opacity-70 hover:bg-white/10 hover:opacity-100"
        >
          <X aria-hidden className="size-4" />
        </button>
      </div>
    </div>
  );
}
