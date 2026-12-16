import type { GameCardModel } from "../types";
import { OverviewItem } from "./OverviewItem";

interface Props {
  open: GameCardModel[];
  played: GameCardModel[];
  onSelect: (id: number) => void;
  /** Card with its own heading (sidebar), or plain inside a dialog that has one. */
  framed?: boolean;
}

/** Table of contents of the list: beside it on large screens, in a sheet on small ones. */
export function ListOverview({ open, played, onSelect, framed = true }: Props) {
  return (
    <nav
      aria-label="List overview"
      className={
        framed ? "rounded-2xl border border-line bg-surface p-3 shadow-card" : "-mx-2.5 -mt-2"
      }
    >
      <div className="px-2.5 pt-1 pb-2">
        {framed && <h2 className="font-semibold">Overview</h2>}
        <p className="text-xs text-subtle">
          {open.length} {open.length === 1 ? "game" : "games"}
          {played.length > 0 && ` · ${played.length} played`}
        </p>
      </div>

      {open.length > 0 && (
        <ol className="flex flex-col">
          {open.map((game, index) => (
            <OverviewItem
              key={game.id}
              title={game.title}
              rank={index + 1}
              score={game.score}
              onSelect={() => onSelect(game.id)}
            />
          ))}
        </ol>
      )}

      {played.length > 0 && (
        <>
          <h3 className="mt-3 border-t border-line px-2.5 pt-3 pb-1 text-xs font-semibold tracking-wider text-subtle uppercase">
            Already played
          </h3>
          <ul className="flex flex-col opacity-75">
            {played.map((game) => (
              <OverviewItem
                key={game.id}
                title={game.title}
                score={game.score}
                onSelect={() => onSelect(game.id)}
              />
            ))}
          </ul>
        </>
      )}
    </nav>
  );
}
