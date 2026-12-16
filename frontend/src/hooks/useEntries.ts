import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "../api";
import { errorMessage } from "../lib/errors";
import type { EntryChanges, EntryView, NewManualEntry, VoteValue } from "../types";
import { usePolling } from "./usePolling";

const POLL_MS = 10_000;
/** Faster while the backend is still fetching prices. */
const POLL_LOADING_PRICES_MS = 4_000;

/**
 * The list's games, as scored and sorted by the backend, plus the current
 * member's actions on them. Votes, ownership, "played" and removal are
 * applied optimistically and then reconciled with a fresh load.
 */
export function useEntries(token: string, memberId: number) {
  const [entries, setEntries] = useState<EntryView[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [addingId, setAddingId] = useState<string | null>(null);

  // A load that overlaps a mutation may carry stale data and is dropped.
  const version = useRef(0);
  const pending = useRef(0);

  const load = useCallback(async () => {
    const startedAt = version.current;
    try {
      const next = await api.listEntries(token);
      if (pending.current === 0 && startedAt === version.current) {
        setEntries(next);
        setLoadError(null);
      }
    } catch (err) {
      setLoadError(errorMessage(err));
    }
  }, [token]);

  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect -- loads data from the server
    void load();
  }, [load]);

  const pricesLoading = entries?.some((entry) => entry.price?.status === "loading") ?? false;
  usePolling(() => void load(), pricesLoading ? POLL_LOADING_PRICES_MS : POLL_MS);

  /** Applies `apply` locally, then calls the backend; resolves to whether that worked. */
  const mutate = useCallback(
    async (apply: (entries: EntryView[]) => EntryView[], call: () => Promise<unknown>) => {
      version.current += 1;
      pending.current += 1;
      setActionError(null);
      setEntries((current) => (current ? apply(current) : current));
      let ok = true;
      try {
        await call();
      } catch (err) {
        ok = false;
        setActionError(errorMessage(err));
      } finally {
        pending.current -= 1;
      }
      // Also reverts the optimistic change if the call failed.
      if (pending.current === 0) await load();
      return ok;
    },
    [load],
  );

  const setVote = useCallback(
    (entryId: number, value: VoteValue | null) =>
      mutate(
        updateOne(entryId, (entry) => {
          const others = entry.votes.filter((v) => v.member_id !== memberId);
          const votes = value === null ? others : [...others, { member_id: memberId, value }];
          return { ...entry, votes, score: score(votes, entry.owners) };
        }),
        () =>
          value === null
            ? api.unvote(token, entryId, memberId)
            : api.vote(token, entryId, memberId, value),
      ),
    [memberId, mutate, token],
  );

  const toggleOwned = useCallback(
    (entryId: number) => {
      const owned = entries?.find((e) => e.id === entryId)?.owners.includes(memberId) ?? false;
      return mutate(
        updateOne(entryId, (entry) => {
          const owners = owned
            ? entry.owners.filter((id) => id !== memberId)
            : [...entry.owners, memberId];
          return { ...entry, owners, score: score(entry.votes, owners) };
        }),
        () => api.setOwned(token, entryId, memberId, !owned),
      );
    },
    [entries, memberId, mutate, token],
  );

  const setPlayed = useCallback(
    (entryId: number, played: boolean) =>
      mutate(
        updateOne(entryId, (entry) => ({
          ...entry,
          played_at: played ? (entry.played_at ?? new Date().toISOString()) : null,
        })),
        () => api.setPlayed(token, entryId, played),
      ),
    [mutate, token],
  );

  const remove = useCallback(
    (entryId: number) =>
      mutate(
        (current) => current.filter((e) => e.id !== entryId),
        () => api.removeEntry(token, entryId),
      ),
    [mutate, token],
  );

  const restore = useCallback(
    (entryId: number) =>
      mutate(
        (current) => current,
        () => api.restoreEntry(token, entryId),
      ),
    [mutate, token],
  );

  /** Adds a provider game; resolves to whether it worked. */
  const addGame = useCallback(
    async (externalId: string) => {
      setAddingId(externalId);
      setActionError(null);
      try {
        await api.addProviderGame(token, externalId, memberId);
        await load();
        return true;
      } catch (err) {
        setActionError(errorMessage(err));
        return false;
      } finally {
        setAddingId(null);
      }
    },
    [load, memberId, token],
  );

  /** Adds a manual entry. Errors are thrown, so the form can show them inline. */
  const addManual = useCallback(
    async (entry: NewManualEntry) => {
      await api.addManualEntry(token, entry, memberId);
      await load();
    },
    [load, memberId, token],
  );

  /** Edits an entry. Errors are thrown, so the form can show them inline. */
  const update = useCallback(
    async (entryId: number, changes: EntryChanges) => {
      await api.updateEntry(token, entryId, changes);
      await load();
    },
    [load, token],
  );

  const dismissError = useCallback(() => setActionError(null), []);

  return {
    entries,
    reload: load,
    loadError,
    actionError,
    dismissError,
    addingId,
    setVote,
    toggleOwned,
    setPlayed,
    remove,
    restore,
    addGame,
    addManual,
    update,
  };
}

function updateOne(entryId: number, apply: (entry: EntryView) => EntryView) {
  return (entries: EntryView[]) => entries.map((e) => (e.id === entryId ? apply(e) : e));
}

/** Same rule as the backend (domain/ranking.rs): votes plus one per owner. */
function score(votes: EntryView["votes"], owners: number[]): number {
  return votes.reduce((sum, vote) => sum + vote.value, 0) + owners.length;
}
