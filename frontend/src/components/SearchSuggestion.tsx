import { Check, Plus } from "lucide-react";
import type { GameSummary } from "../types";
import { GameCover } from "./GameCover";
import { Spinner } from "./Spinner";

interface Props {
  game: GameSummary;
  onList: boolean;
  adding: boolean;
  disabled: boolean;
  onSelect: () => void;
}

export function SearchSuggestion({ game, onList, adding, disabled, onSelect }: Props) {
  return (
    <li>
      <button
        type="button"
        disabled={onList || disabled}
        onClick={onSelect}
        className="flex w-full items-center gap-3 px-3 py-2 text-left transition-colors enabled:hover:bg-surface-muted disabled:cursor-default"
      >
        <GameCover title={game.title} src={game.cover_url} className="w-16" />
        <span className="min-w-0 flex-1 truncate font-medium">{game.title}</span>
        {onList ? (
          <span className="inline-flex items-center gap-1 text-xs whitespace-nowrap text-subtle">
            <Check aria-hidden className="size-3.5" /> On the list
          </span>
        ) : adding ? (
          <Spinner className="size-5 text-accent" />
        ) : (
          <span className="grid size-7 place-items-center rounded-lg bg-accent-soft text-accent">
            <Plus aria-label="Add" className="size-4" />
          </span>
        )}
      </button>
    </li>
  );
}
