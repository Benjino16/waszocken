import type { Member } from "../types";
import { Avatar } from "./Avatar";

interface Props {
  members: Member[];
  onSelect: (id: number) => void;
}

export function MemberPicker({ members, onSelect }: Props) {
  return (
    <ul className="grid grid-cols-2 gap-2">
      {members.map((member) => (
        <li key={member.id}>
          <button
            type="button"
            onClick={() => onSelect(member.id)}
            className="flex w-full items-center gap-2.5 rounded-xl border border-line bg-surface p-2.5 text-left transition-colors hover:border-accent hover:bg-accent-soft"
          >
            <Avatar name={member.name} />
            <span className="truncate font-medium">{member.name}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}
