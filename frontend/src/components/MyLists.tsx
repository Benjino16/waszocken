import type { SavedList } from "../types";
import { Card } from "./Card";
import { MyListRow } from "./MyListRow";

interface Props {
  lists: SavedList[];
  confirmingId: string | null;
  onOpen: (localId: string) => void;
  onAskForget: (localId: string) => void;
  onForget: (localId: string) => void;
  onCancel: () => void;
}

/** Lists opened in this browser (UC-3). */
export function MyLists({ lists, confirmingId, onOpen, onAskForget, onForget, onCancel }: Props) {
  return (
    <Card className="flex flex-col gap-2">
      <div>
        <h2 className="font-semibold">Your lists</h2>
        <p className="text-xs text-subtle">Saved in this browser only.</p>
      </div>
      <ul className="-mx-2.5 flex flex-col">
        {lists.map((list) => (
          <MyListRow
            key={list.localId}
            name={list.name}
            openedLabel={list.openedLabel}
            confirming={confirmingId === list.localId}
            onOpen={() => onOpen(list.localId)}
            onAskForget={() => onAskForget(list.localId)}
            onForget={() => onForget(list.localId)}
            onCancel={onCancel}
          />
        ))}
      </ul>
    </Card>
  );
}
