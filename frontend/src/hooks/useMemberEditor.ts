import { useCallback, useState, type SubmitEvent } from "react";
import { errorMessage } from "../lib/errors";
import type { Member } from "../types";

/** Renaming members inline, and removing them after a confirmation (UC-8, UC-9). */
export function useMemberEditor(
  rename: (memberId: number, name: string) => Promise<void>,
  remove: (memberId: number) => Promise<void>,
) {
  const [editingId, setEditingId] = useState<number | null>(null);
  const [editName, setEditName] = useState("");
  const [confirmingId, setConfirmingId] = useState<number | null>(null);
  const [busyId, setBusyId] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  const startEdit = useCallback((member: Member) => {
    setEditingId(member.id);
    setEditName(member.name);
    setConfirmingId(null);
    setError(null);
  }, []);

  const askRemove = useCallback((memberId: number) => {
    setConfirmingId(memberId);
    setEditingId(null);
    setError(null);
  }, []);

  const cancel = useCallback(() => {
    setEditingId(null);
    setConfirmingId(null);
    setError(null);
  }, []);

  const run = useCallback(async (memberId: number, action: () => Promise<void>) => {
    setBusyId(memberId);
    setError(null);
    try {
      await action();
      setEditingId(null);
      setConfirmingId(null);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusyId(null);
    }
  }, []);

  const submitRename = useCallback(
    (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      if (editingId !== null) void run(editingId, () => rename(editingId, editName));
    },
    [editName, editingId, rename, run],
  );

  const confirmRemove = useCallback(() => {
    if (confirmingId !== null) void run(confirmingId, () => remove(confirmingId));
  }, [confirmingId, remove, run]);

  return {
    editingId,
    editName,
    setEditName,
    confirmingId,
    busyId,
    error,
    startEdit,
    askRemove,
    cancel,
    submitRename,
    confirmRemove,
  };
}
