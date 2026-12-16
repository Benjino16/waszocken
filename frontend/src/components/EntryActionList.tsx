import { CircleCheckBig, Pencil, RotateCcw, Trash2 } from "lucide-react";
import { ActionItem } from "./ActionItem";

interface Props {
  isManual: boolean;
  played: boolean;
  onEdit: () => void;
  onTogglePlayed: () => void;
  onRemove: () => void;
}

export function EntryActionList({ isManual, played, onEdit, onTogglePlayed, onRemove }: Props) {
  return (
    <ul className="-mx-2 flex flex-col">
      <ActionItem
        icon={<Pencil className="size-[18px]" />}
        label={isManual ? "Edit" : "Edit note"}
        hint={isManual ? undefined : "Title and cover come from Steam."}
        onClick={onEdit}
      />
      <ActionItem
        icon={
          played ? (
            <RotateCcw className="size-[18px]" />
          ) : (
            <CircleCheckBig className="size-[18px]" />
          )
        }
        label={played ? "Mark as not played" : "Mark as played"}
        hint={
          played
            ? "Moves back into the list, votes can be changed again."
            : "Moves to the bottom, votes are frozen."
        }
        onClick={onTogglePlayed}
      />
      <ActionItem
        icon={<Trash2 className="size-[18px]" />}
        label="Remove"
        hint="Can be undone right afterwards."
        danger
        onClick={onRemove}
      />
    </ul>
  );
}
