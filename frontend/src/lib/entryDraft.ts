import type { EntryChanges, EntryView, ManualEntryDraft, NewManualEntry } from "../types";
import { normalizeUrl } from "./url";

export const EMPTY_DRAFT: ManualEntryDraft = { title: "", coverUrl: "", linkUrl: "", note: "" };

export function draftFromEntry(entry: EntryView): ManualEntryDraft {
  return {
    title: entry.title,
    coverUrl: entry.cover_url ?? "",
    linkUrl: entry.link_url ?? "",
    note: entry.note ?? "",
  };
}

export function toNewManualEntry(draft: ManualEntryDraft): NewManualEntry {
  return {
    title: draft.title,
    cover_url: normalizeUrl(draft.coverUrl),
    link_url: normalizeUrl(draft.linkUrl),
    note: draft.note.trim() || null,
  };
}

/** Provider entries only take the note (the backend rejects anything else). */
export function toEntryChanges(draft: ManualEntryDraft, noteOnly: boolean): EntryChanges {
  const note = draft.note.trim() || null;
  return noteOnly ? { note } : { ...toNewManualEntry(draft), note };
}
