import { PencilLine, Search } from "lucide-react";
import { Button } from "./Button";

export function EmptyState({ onCreateManual }: { onCreateManual: () => void }) {
  return (
    <div className="flex flex-col items-center gap-2 rounded-2xl border border-dashed border-line px-6 py-12 text-center">
      <Search aria-hidden className="size-8 text-subtle" />
      <h2 className="font-semibold">No games yet</h2>
      <p className="max-w-xs text-sm text-muted">
        Search for a game above and add it – then the group can vote.
      </p>
      <Button
        variant="ghost"
        size="sm"
        className="mt-1"
        onClick={onCreateManual}
        icon={<PencilLine className="size-4" />}
      >
        Add a custom entry
      </Button>
    </div>
  );
}
