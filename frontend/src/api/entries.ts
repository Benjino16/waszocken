import type { Entry, EntryChanges, EntryView, NewManualEntry, VoteValue } from "../types";
import { request } from "./client";

/** Active entries, scored and in list order. Also triggers price refreshes. */
export function listEntries(token: string, signal?: AbortSignal): Promise<EntryView[]> {
  return request("/list/entries", { token, signal });
}

/** Removed entries, most recently removed first. */
export function listRemovedEntries(token: string, signal?: AbortSignal): Promise<Entry[]> {
  return request("/list/entries/removed", { token, signal });
}

export function addProviderGame(
  token: string,
  externalId: string,
  addedBy: number,
): Promise<Entry> {
  return request("/list/entries/provider", {
    method: "POST",
    token,
    body: { external_id: externalId, added_by: addedBy },
  });
}

export function addManualEntry(
  token: string,
  entry: NewManualEntry,
  addedBy: number,
): Promise<Entry> {
  return request("/list/entries/manual", {
    method: "POST",
    token,
    body: { ...entry, added_by: addedBy },
  });
}

/** Provider entries only accept `note`; title, cover and link come from the provider. */
export function updateEntry(token: string, entryId: number, changes: EntryChanges): Promise<Entry> {
  return request(`/list/entries/${entryId}`, { method: "PATCH", token, body: changes });
}

export function setPlayed(token: string, entryId: number, played: boolean): Promise<Entry> {
  return request(`/list/entries/${entryId}/played`, { method: played ? "PUT" : "DELETE", token });
}

/** Soft delete; see `restoreEntry`. */
export function removeEntry(token: string, entryId: number): Promise<void> {
  return request(`/list/entries/${entryId}`, { method: "DELETE", token });
}

export function restoreEntry(token: string, entryId: number): Promise<Entry> {
  return request(`/list/entries/${entryId}/restore`, { method: "POST", token });
}

export function vote(
  token: string,
  entryId: number,
  memberId: number,
  value: VoteValue,
): Promise<void> {
  return request(`/list/entries/${entryId}/votes/${memberId}`, {
    method: "PUT",
    token,
    body: { value },
  });
}

export function unvote(token: string, entryId: number, memberId: number): Promise<void> {
  return request(`/list/entries/${entryId}/votes/${memberId}`, { method: "DELETE", token });
}

export function setOwned(
  token: string,
  entryId: number,
  memberId: number,
  owned: boolean,
): Promise<void> {
  return request(`/list/entries/${entryId}/owners/${memberId}`, {
    method: owned ? "PUT" : "DELETE",
    token,
  });
}
