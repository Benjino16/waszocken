import { ApiError } from "../api";

// Backend error codes (see backend/src/api/error.rs and the services).
const MESSAGES: Record<string, string> = {
  network: "Can't reach the server.",
  too_many_requests: "Too many requests – please wait a moment.",
  not_found: "Not found.",
  unauthorized: "No access to this list.",
  provider_unavailable: "Game search is unavailable right now.",
  name_empty: "Please enter a name.",
  name_too_long: "The name is too long (max. 100 characters).",
  member_name_taken: "That name is already taken in this list.",
  member_unknown: "You're no longer part of this list. Please choose again.",
  entry_exists: "This game is already on the list.",
  entry_removed: "This game was removed. You can restore it in the settings.",
  entry_title_taken: "An entry with this title already exists.",
  entry_played: "This game has been played – votes are frozen.",
  game_unknown: "Game not found.",
  title_empty: "Please enter a title.",
  title_too_long: "The title is too long (max. 200 characters).",
  note_too_long: "The note is too long (max. 500 characters).",
  region_invalid: "Invalid region.",
  provider_entry_readonly: "Only the note can be changed for Steam games.",
  url_invalid: "Links must start with http:// or https://.",
  vote_invalid: "Invalid vote.",
};

const FALLBACK = "Something went wrong.";

export function errorMessage(err: unknown): string {
  if (err instanceof ApiError) return MESSAGES[err.code] ?? FALLBACK;
  return FALLBACK;
}

export function isAbort(err: unknown): boolean {
  return err instanceof DOMException && err.name === "AbortError";
}
