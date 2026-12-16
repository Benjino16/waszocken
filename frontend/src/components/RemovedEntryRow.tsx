import { RotateCcw } from "lucide-react";
import { Button } from "./Button";
import { GameCover } from "./GameCover";

interface Props {
  title: string;
  coverUrl: string | null;
  removedLabel: string;
  restoring: boolean;
  disabled: boolean;
  onRestore: () => void;
}

export function RemovedEntryRow({
  title,
  coverUrl,
  removedLabel,
  restoring,
  disabled,
  onRestore,
}: Props) {
  return (
    <li className="flex items-center gap-3 py-1.5">
      <GameCover title={title} src={coverUrl} className="w-16" />
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium">{title}</p>
        <p className="text-xs text-subtle">{removedLabel}</p>
      </div>
      <Button
        size="sm"
        variant="secondary"
        loading={restoring}
        disabled={disabled}
        onClick={onRestore}
        icon={<RotateCcw className="size-4" />}
      >
        <span className="sr-only sm:not-sr-only">Restore</span>
      </Button>
    </li>
  );
}
