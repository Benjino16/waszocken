import type { GameSummary } from "../types";
import { request } from "./client";

/** Provider search in the list's region; the query needs at least 2 characters. */
export function searchGames(
  token: string,
  query: string,
  signal?: AbortSignal,
): Promise<GameSummary[]> {
  return request(`/list/search?q=${encodeURIComponent(query)}`, { token, signal });
}
