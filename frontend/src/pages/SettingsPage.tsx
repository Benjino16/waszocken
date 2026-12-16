import { CopyLinkField } from "../components/CopyLinkField";
import { ErrorBanner } from "../components/ErrorBanner";
import { LinkWarning } from "../components/LinkWarning";
import { ListSettingsForm } from "../components/ListSettingsForm";
import { MemberSettingsRow } from "../components/MemberSettingsRow";
import { RemovedEntryRow } from "../components/RemovedEntryRow";
import { SettingsSection } from "../components/SettingsSection";
import { Spinner } from "../components/Spinner";
import { useClipboard } from "../hooks/useClipboard";
import { useListSettingsForm } from "../hooks/useListSettingsForm";
import { useMemberEditor } from "../hooks/useMemberEditor";
import { useRemovedEntries } from "../hooks/useRemovedEntries";
import { formatDate } from "../lib/format";
import { inviteLink } from "../lib/links";
import { regionOptions } from "../lib/regions";
import type { List, ListChanges, Member } from "../types";

export interface SettingsActions {
  updateList: (changes: ListChanges) => Promise<void>;
  renameMember: (memberId: number, name: string) => Promise<void>;
  removeMember: (memberId: number) => Promise<void>;
}

interface Props extends SettingsActions {
  token: string;
  list: List;
  members: Member[];
  memberId: number;
  /** Reloads the games, e.g. for prices in the new region or a restored game. */
  onGamesChanged: () => void;
}

/** Shown in a dialog from the gear icon in the list header. */
export function SettingsPage({
  token,
  list,
  members,
  memberId,
  updateList,
  renameMember,
  removeMember,
  onGamesChanged,
}: Props) {
  const listForm = useListSettingsForm(list, updateList, onGamesChanged);
  const memberEditor = useMemberEditor(renameMember, removeMember);
  const removed = useRemovedEntries(token, onGamesChanged);
  const { copied, copy } = useClipboard();
  const link = inviteLink(token);

  return (
    <div className="flex flex-col gap-5">
      <SettingsSection title="List">
        <ListSettingsForm
          name={listForm.name}
          onNameChange={listForm.setName}
          region={listForm.region}
          regions={regionOptions(list.region)}
          onRegionChange={listForm.setRegion}
          regionChanged={listForm.regionChanged}
          error={listForm.error}
          saving={listForm.saving}
          saved={listForm.saved}
          canSubmit={listForm.canSubmit}
          onSubmit={(e) => void listForm.submit(e)}
        />
      </SettingsSection>

      <SettingsSection title="Members" description={`${members.length} in this list`}>
        {memberEditor.error && <ErrorBanner message={memberEditor.error} />}
        <ul className="-my-1.5 flex flex-col">
          {members.map((member) => (
            <MemberSettingsRow
              key={member.id}
              member={member}
              isSelf={member.id === memberId}
              mode={
                memberEditor.editingId === member.id
                  ? "edit"
                  : memberEditor.confirmingId === member.id
                    ? "confirm-remove"
                    : "view"
              }
              busy={memberEditor.busyId === member.id}
              editName={memberEditor.editName}
              onEditNameChange={memberEditor.setEditName}
              onStartEdit={() => memberEditor.startEdit(member)}
              onSubmitRename={memberEditor.submitRename}
              onAskRemove={() => memberEditor.askRemove(member.id)}
              onConfirmRemove={memberEditor.confirmRemove}
              onCancel={memberEditor.cancel}
            />
          ))}
        </ul>
      </SettingsSection>

      <SettingsSection title="Removed games" description="Bring removed games back to the list.">
        {removed.error && <ErrorBanner message={removed.error} />}
        {removed.entries === null ? (
          !removed.error && <Spinner className="size-5 text-subtle" />
        ) : removed.entries.length === 0 ? (
          <p className="text-sm text-subtle">No removed games.</p>
        ) : (
          <ul className="-my-1.5 flex flex-col">
            {removed.entries.map((entry) => (
              <RemovedEntryRow
                key={entry.id}
                title={entry.title}
                coverUrl={entry.cover_url}
                removedLabel={
                  entry.removed_at ? `Removed on ${formatDate(entry.removed_at)}` : "Removed"
                }
                restoring={removed.restoringId === entry.id}
                disabled={removed.restoringId !== null}
                onRestore={() => void removed.restore(entry.id)}
              />
            ))}
          </ul>
        )}
      </SettingsSection>

      <SettingsSection title="Invite link">
        <CopyLinkField link={link} copied={copied} onCopy={() => void copy(link)} />
        <LinkWarning />
      </SettingsSection>
    </div>
  );
}
