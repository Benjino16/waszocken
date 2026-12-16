import { ChevronRight, X } from "lucide-react";
import { Button } from "./Button";

interface Props {
  name: string | null;
  openedLabel: string;
  confirming: boolean;
  onOpen: () => void;
  onAskForget: () => void;
  onForget: () => void;
  onCancel: () => void;
}

export function MyListRow({
  name,
  openedLabel,
  confirming,
  onOpen,
  onAskForget,
  onForget,
  onCancel,
}: Props) {
  if (confirming) {
    return (
      <li className="my-1 flex flex-col gap-2 rounded-xl bg-negative-soft p-3">
        <p className="text-sm">
          Remove <strong>{name ?? "this list"}</strong> from this device? The list itself stays, but
          you'll need the invite link to open it here again.
        </p>
        <div className="flex justify-end gap-2">
          <Button size="sm" variant="ghost" onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" variant="danger" onClick={onForget}>
            Remove
          </Button>
        </div>
      </li>
    );
  }

  return (
    <li className="flex items-center gap-1">
      <button
        type="button"
        onClick={onOpen}
        className="group flex min-w-0 flex-1 items-center gap-3 rounded-xl px-2.5 py-2 text-left hover:bg-surface-muted"
      >
        <span className="min-w-0 flex-1">
          <span className="block truncate font-medium">{name ?? "Unnamed list"}</span>
          <span className="block text-xs text-subtle">{openedLabel}</span>
        </span>
        <ChevronRight aria-hidden className="size-4 shrink-0 text-subtle group-hover:text-fg" />
      </button>
      <button
        type="button"
        onClick={onAskForget}
        aria-label={`Remove ${name ?? "list"} from this device`}
        title="Remove from this device"
        className="grid size-9 shrink-0 place-items-center rounded-lg text-subtle hover:bg-negative-soft hover:text-negative"
      >
        <X aria-hidden className="size-4" />
      </button>
    </li>
  );
}
