import { Pencil, Trash2 } from "lucide-react";
import type { SubmitEvent } from "react";
import type { Member } from "../types";
import { Avatar } from "./Avatar";
import { Button } from "./Button";

interface Props {
  member: Member;
  isSelf: boolean;
  mode: "view" | "edit" | "confirm-remove";
  busy: boolean;
  editName: string;
  onEditNameChange: (name: string) => void;
  onStartEdit: () => void;
  onSubmitRename: (event: SubmitEvent<HTMLFormElement>) => void;
  onAskRemove: () => void;
  onConfirmRemove: () => void;
  onCancel: () => void;
}

export function MemberSettingsRow({
  member,
  isSelf,
  mode,
  busy,
  editName,
  onEditNameChange,
  onStartEdit,
  onSubmitRename,
  onAskRemove,
  onConfirmRemove,
  onCancel,
}: Props) {
  if (mode === "edit") {
    return (
      <li>
        <form className="flex items-center gap-2 py-1.5" onSubmit={onSubmitRename}>
          <Avatar name={editName || member.name} />
          <input
            aria-label={`New name for ${member.name}`}
            value={editName}
            onChange={(e) => onEditNameChange(e.target.value)}
            maxLength={100}
            autoFocus
            className="h-9 min-w-0 flex-1 rounded-lg border border-line bg-surface px-2.5 text-[16px] focus:border-accent focus:ring-4 focus:ring-ring focus:outline-none"
          />
          <Button size="sm" variant="ghost" onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" type="submit" loading={busy} disabled={!editName.trim()}>
            OK
          </Button>
        </form>
      </li>
    );
  }

  if (mode === "confirm-remove") {
    return (
      <li className="my-1 flex flex-col gap-2 rounded-xl bg-negative-soft p-3">
        <p className="text-sm">
          Remove <strong>{member.name}</strong>? All their votes and “I have it” marks will be
          deleted, which can't be undone. Games they added stay.
          {isSelf && " Afterwards you'll choose who you are again."}
        </p>
        <div className="flex justify-end gap-2">
          <Button size="sm" variant="ghost" onClick={onCancel}>
            Cancel
          </Button>
          <Button size="sm" variant="danger" loading={busy} onClick={onConfirmRemove}>
            Remove
          </Button>
        </div>
      </li>
    );
  }

  return (
    <li className="flex items-center gap-2.5 py-1.5">
      <Avatar name={member.name} />
      <span className="min-w-0 flex-1 truncate font-medium">
        {member.name}
        {isSelf && <span className="ml-1.5 text-sm font-normal text-subtle">(you)</span>}
      </span>
      <button
        type="button"
        onClick={onStartEdit}
        aria-label={`Rename ${member.name}`}
        className="grid size-9 place-items-center rounded-lg text-subtle hover:bg-surface-muted hover:text-fg"
      >
        <Pencil aria-hidden className="size-4" />
      </button>
      <button
        type="button"
        onClick={onAskRemove}
        aria-label={`Remove ${member.name}`}
        className="grid size-9 place-items-center rounded-lg text-subtle hover:bg-negative-soft hover:text-negative"
      >
        <Trash2 aria-hidden className="size-4" />
      </button>
    </li>
  );
}
