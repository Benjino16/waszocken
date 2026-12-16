import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "../api";
import { errorMessage, isAbort } from "../lib/errors";
import type { GameSummary } from "../types";
import { useDebouncedValue } from "./useDebouncedValue";

const DEBOUNCE_MS = 300;
/** Same minimum as the backend (`query_too_short`). */
const MIN_QUERY_LEN = 2;

/** Typeahead search over the game provider, with a per-session cache. */
export function useGameSearch(token: string) {
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [results, setResults] = useState<GameSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const cache = useRef(new Map<string, GameSummary[]>());

  const trimmed = query.trim();
  // Counts code points, so "日本" counts as two characters, not as UTF-16 units.
  // eslint-disable-next-line @typescript-eslint/no-misused-spread
  const searchable = [...trimmed].length >= MIN_QUERY_LEN;
  const debounced = useDebouncedValue(searchable ? trimmed : "", DEBOUNCE_MS);

  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect -- loads data from the server
    setError(null);
    if (!debounced) {
      setResults([]);
      setLoading(false);
      return;
    }
    const key = debounced.toLowerCase();
    const cached = cache.current.get(key);
    if (cached) {
      setResults(cached);
      setLoading(false);
      return;
    }

    const controller = new AbortController();
    setLoading(true);
    api
      .searchGames(token, debounced, controller.signal)
      .then((games) => {
        cache.current.set(key, games);
        setResults(games);
      })
      .catch((err: unknown) => {
        if (!isAbort(err)) setError(errorMessage(err));
      })
      .finally(() => {
        if (!controller.signal.aborted) setLoading(false);
      });
    return () => controller.abort();
  }, [debounced, token]);

  const changeQuery = useCallback((value: string) => {
    setQuery(value);
    setOpen(true);
  }, []);

  const reset = useCallback(() => {
    setQuery("");
    setOpen(false);
  }, []);

  return {
    query,
    setQuery: changeQuery,
    open: open && searchable,
    setOpen,
    reset,
    results: debounced === trimmed ? results : [],
    // Also "searching" while the debounce is still waiting.
    loading: searchable && (loading || debounced !== trimmed),
    error,
  };
}
