import { PencilLine, Search, X } from "lucide-react";
import type { GameSummary } from "../types";
import { SearchSuggestion } from "./SearchSuggestion";
import { Spinner } from "./Spinner";

interface Props {
  query: string;
  onQueryChange: (query: string) => void;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onClear: () => void;
  results: GameSummary[];
  loading: boolean;
  error: string | null;
  /** External ids already on the list. */
  listedIds: Set<string>;
  addingId: string | null;
  onSelect: (game: GameSummary) => void;
  /** Opens the form for a manual entry, titled with the query. */
  onCreateManual: () => void;
}

export function SearchBox({
  query,
  onQueryChange,
  open,
  onOpenChange,
  onClear,
  results,
  loading,
  error,
  listedIds,
  addingId,
  onSelect,
  onCreateManual,
}: Props) {
  return (
    // Only catches focus leaving and Escape from the input and results inside.
    // eslint-disable-next-line jsx-a11y/no-static-element-interactions
    <div
      className="relative"
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) onOpenChange(false);
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") onOpenChange(false);
      }}
    >
      <label className="relative block">
        <span className="sr-only">Search and add a game</span>
        <Search
          aria-hidden
          className="pointer-events-none absolute top-1/2 left-3.5 size-[18px] -translate-y-1/2 text-subtle"
        />
        <input
          type="search"
          value={query}
          onChange={(e) => onQueryChange(e.target.value)}
          onFocus={() => onOpenChange(true)}
          placeholder="Search and add a game …"
          autoComplete="off"
          enterKeyHint="search"
          role="combobox"
          aria-expanded={open}
          aria-controls="search-results"
          className="h-11 w-full rounded-xl border border-line bg-surface pr-10 pl-10 text-[16px] text-fg placeholder:text-subtle focus:border-accent focus:ring-4 focus:ring-ring focus:outline-none [&::-webkit-search-cancel-button]:hidden"
        />
        <span className="absolute top-1/2 right-2 -translate-y-1/2">
          {loading ? (
            <Spinner className="m-1.5 size-4 text-subtle" />
          ) : (
            query && (
              <button
                type="button"
                onClick={onClear}
                aria-label="Clear search"
                className="grid size-7 place-items-center rounded-lg text-subtle hover:bg-surface-muted hover:text-fg"
              >
                <X aria-hidden className="size-4" />
              </button>
            )
          )}
        </span>
      </label>

      {open && (
        <div
          id="search-results"
          className="absolute inset-x-0 top-full z-20 mt-2 max-h-[min(24rem,60dvh)] overflow-y-auto rounded-xl border border-line bg-surface py-1 shadow-lg"
        >
          {error ? (
            <p className="px-3 py-3 text-sm text-negative">{error}</p>
          ) : results.length > 0 ? (
            <ul>
              {results.map((game) => (
                <SearchSuggestion
                  key={game.external_id}
                  game={game}
                  onList={listedIds.has(game.external_id)}
                  adding={addingId === game.external_id}
                  disabled={addingId !== null}
                  onSelect={() => onSelect(game)}
                />
              ))}
            </ul>
          ) : (
            <p className="px-3 py-3 text-sm text-muted">
              {loading ? "Searching …" : "No games found."}
            </p>
          )}
          <button
            type="button"
            onClick={onCreateManual}
            className="mt-1 flex w-full items-center gap-3 border-t border-line px-3 py-2.5 text-left text-sm hover:bg-surface-muted"
          >
            <span className="grid size-7 shrink-0 place-items-center rounded-lg bg-surface-muted text-muted">
              <PencilLine aria-hidden className="size-4" />
            </span>
            <span className="min-w-0 flex-1 truncate">
              Add “<span className="font-medium">{query.trim()}</span>” as a custom entry
            </span>
          </button>
        </div>
      )}
    </div>
  );
}
