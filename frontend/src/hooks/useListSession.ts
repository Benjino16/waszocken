import { useCallback, useEffect, useState } from "react";
import * as api from "../api";
import { ApiError } from "../api";
import { errorMessage, isAbort } from "../lib/errors";
import { updateStoredList } from "../lib/storage";
import type { List, ListChanges, Member } from "../types";
import { usePolling } from "./usePolling";

/** New members can join at any time; their count matters for "x/n own it". */
const MEMBERS_POLL_MS = 30_000;

type Status = "loading" | "ready" | "not_found" | "error";

/** The list behind a token and its members. */
export function useListSession(token: string) {
  const [status, setStatus] = useState<Status>("loading");
  const [list, setList] = useState<List | null>(null);
  const [members, setMembers] = useState<Member[]>([]);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(
    async (signal?: AbortSignal) => {
      try {
        const [nextList, nextMembers] = await Promise.all([
          api.getList(token, signal),
          api.listMembers(token, signal),
        ]);
        setList(nextList);
        setMembers(nextMembers);
        setStatus("ready");
        updateStoredList(token, { name: nextList.name });
      } catch (err) {
        if (isAbort(err)) return;
        if (err instanceof ApiError && err.status === 404) {
          setStatus("not_found");
        } else {
          setError(errorMessage(err));
          // Keep showing the list if only a refresh failed.
          setStatus((current) => (current === "ready" ? current : "error"));
        }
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

  usePolling(() => void load(), status === "ready" ? MEMBERS_POLL_MS : null);

  const retry = useCallback(() => {
    setStatus("loading");
    setError(null);
    void load();
  }, [load]);

  const addMember = useCallback(
    async (name: string) => {
      const member = await api.createMember(token, name);
      setMembers((current) => [...current, member].sort((a, b) => a.name.localeCompare(b.name)));
      return member;
    },
    [token],
  );

  // Settings. Errors are thrown so the settings forms can show them inline.

  const updateList = useCallback(
    async (changes: ListChanges) => {
      const next = await api.updateList(token, changes);
      setList(next);
      updateStoredList(token, { name: next.name });
    },
    [token],
  );

  const renameMember = useCallback(
    async (memberId: number, name: string) => {
      await api.renameMember(token, memberId, name);
      await load();
    },
    [load, token],
  );

  const removeMember = useCallback(
    async (memberId: number) => {
      await api.removeMember(token, memberId);
      await load();
    },
    [load, token],
  );

  return {
    status,
    list,
    members,
    error,
    retry,
    addMember,
    updateList,
    renameMember,
    removeMember,
  };
}
