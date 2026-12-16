import { useCallback, useEffect, useState } from "react";
import { draftFromEntry, toEntryChanges } from "../lib/entryDraft";
import type { EntryChanges, EntryView, ManualEntryDraft } from "../types";
import { useEntryForm } from "./useEntryForm";

const UNDO_MS = 6_000;

interface Actions {
  entries: EntryView[] | null;
  update: (entryId: number, changes: EntryChanges) => Promise<void>;
  setPlayed: (entryId: number, played: boolean) => Promise<boolean>;
  remove: (entryId: number) => Promise<boolean>;
  restore: (entryId: number) => Promise<boolean>;
}

interface Removed {
  id: number;
  title: string;
}

/** The per-game action menu: edit, mark as played, remove (with undo). */
export function useEntryActions({ entries, update, setPlayed, remove, restore }: Actions) {
  const [menuId, setMenuId] = useState<number | null>(null);
  // Fixed when editing starts, in case the entry changes meanwhile.
  const [editing, setEditing] = useState<{ id: number; noteOnly: boolean } | null>(null);
  const [removed, setRemoved] = useState<Removed | null>(null);

  const target = entries?.find((e) => e.id === menuId) ?? null;
  const noteOnly = editing?.noteOnly ?? false;

  const save = useCallback(
    async (draft: ManualEntryDraft) => {
      if (editing) await update(editing.id, toEntryChanges(draft, editing.noteOnly));
    },
    [editing, update],
  );
  const form = useEntryForm(save);

  // The undo offer disappears after a while.
  useEffect(() => {
    if (!removed) return;
    const timer = window.setTimeout(() => setRemoved(null), UNDO_MS);
    return () => window.clearTimeout(timer);
  }, [removed]);

  const openMenu = useCallback((id: number) => setMenuId(id), []);
  const closeMenu = useCallback(() => setMenuId(null), []);

  const edit = useCallback(() => {
    if (!target) return;
    setEditing({ id: target.id, noteOnly: target.provider !== null });
    setMenuId(null);
    form.open(draftFromEntry(target));
  }, [form, target]);

  const togglePlayed = useCallback(() => {
    if (!target) return;
    setMenuId(null);
    void setPlayed(target.id, target.played_at === null);
  }, [setPlayed, target]);

  const removeTarget = useCallback(async () => {
    if (!target) return;
    setMenuId(null);
    if (await remove(target.id)) setRemoved({ id: target.id, title: target.title });
  }, [remove, target]);

  const undoRemove = useCallback(() => {
    if (!removed) return;
    setRemoved(null);
    void restore(removed.id);
  }, [removed, restore]);

  const dismissRemoved = useCallback(() => setRemoved(null), []);

  return {
    target,
    openMenu,
    closeMenu,
    edit,
    togglePlayed,
    remove: removeTarget,
    form,
    noteOnly,
    removed,
    undoRemove,
    dismissRemoved,
  };
}
