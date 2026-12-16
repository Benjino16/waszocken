import { useCallback, useEffect, useState } from "react";
import * as api from "../api";
import { errorMessage, isAbort } from "../lib/errors";
import type { Entry } from "../types";

/** Removed games, for restoring them (UC-24). Loaded when the hook mounts. */
export function useRemovedEntries(token: string, onRestored: () => void) {
  const [entries, setEntries] = useState<Entry[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [restoringId, setRestoringId] = useState<number | null>(null);

  const load = useCallback(
    async (signal?: AbortSignal) => {
      try {
        setEntries(await api.listRemovedEntries(token, signal));
        setError(null);
      } catch (err) {
        if (!isAbort(err)) setError(errorMessage(err));
      }
    },
    [token],
  );

  useEffect(() => {
    const controller = new AbortController();
    // eslint-disable-next-line react-hooks/set-state-in-effect -- loads data from the server
    void load(controller.signal);
    return () => controller.abort();
  }, [load]);

  const restore = useCallback(
    async (entryId: number) => {
      setRestoringId(entryId);
      setError(null);
      try {
        await api.restoreEntry(token, entryId);
        setEntries((current) => current?.filter((e) => e.id !== entryId) ?? current);
        onRestored();
      } catch (err) {
        setError(errorMessage(err));
      } finally {
        setRestoringId(null);
      }
    },
    [onRestored, token],
  );

  return { entries, error, restoringId, restore };
}
