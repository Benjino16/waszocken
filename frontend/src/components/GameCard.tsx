import { EllipsisVertical, ExternalLink } from "lucide-react";
import type { GameCardModel, VoteValue } from "../types";
import { GameBanner } from "./GameBanner";
import { OwnToggle } from "./OwnToggle";
import { OwnerCount } from "./OwnerCount";
import { PriceInfo } from "./PriceInfo";
import { ScoreBadge } from "./ScoreBadge";
import { VoteControl } from "./VoteControl";
import { VoteSummary } from "./VoteSummary";

interface Props {
  game: GameCardModel;
  onVote: (value: VoteValue | null) => void;
  onToggleOwned: () => void;
  onOpenActions: () => void;
}

export function GameCard({ game, onVote, onToggleOwned, onOpenActions }: Props) {
  return (
    <article
      className={`overflow-hidden rounded-2xl border border-line bg-surface shadow-card ${
        game.playedLabel ? "opacity-80" : ""
      }`}
    >
      <GameBanner src={game.backgroundUrl} muted={game.playedLabel !== null}>
        <div className="flex min-h-36 flex-col justify-between gap-6 p-3 sm:min-h-40 sm:p-4">
          <div className="flex items-start justify-between gap-2">
            <ScoreBadge score={game.score} />
            <button
              type="button"
              onClick={onOpenActions}
              aria-label={`Actions for ${game.title}`}
              className="-mt-1 -mr-1 grid size-9 shrink-0 place-items-center rounded-lg bg-black/30 text-white/90 backdrop-blur-sm hover:bg-black/50 hover:text-white"
            >
              <EllipsisVertical aria-hidden className="size-5" />
            </button>
          </div>

          <div className="min-w-0 [text-shadow:0_1px_3px_rgb(0_0_0/0.6)]">
            <h3 className="line-clamp-2 text-xl leading-tight font-bold sm:text-2xl">
              {game.linkUrl ? (
                <a
                  href={game.linkUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="group hover:underline hover:decoration-2 hover:underline-offset-4"
                >
                  {game.title}
                  <ExternalLink
                    aria-label="(opens store page)"
                    className="ml-1.5 inline size-4 align-[-1px] text-white/70 group-hover:text-white"
                  />
                </a>
              ) : (
                game.title
              )}
            </h3>
            {game.note && <p className="mt-1 line-clamp-2 text-sm text-white/85">{game.note}</p>}
            <p className="mt-1 text-xs text-white/70">{game.addedByLabel}</p>
            {game.playedLabel && (
              <span className="mt-1.5 inline-block rounded-md bg-white/20 px-1.5 py-0.5 text-xs font-medium backdrop-blur-sm">
                {game.playedLabel}
              </span>
            )}
          </div>
        </div>
      </GameBanner>

      <div className="flex flex-col gap-3 p-3 sm:p-4">
        <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
          <PriceInfo price={game.price} allOwn={game.allOwn} />
          <OwnerCount
            owned={game.ownerNames.length}
            total={game.memberCount}
            ownerNames={game.ownerNames}
          />
        </div>

        {/* Phones: summary in its own line below the buttons; wider: between them. */}
        <div className="flex flex-wrap items-center gap-x-3 gap-y-2.5 border-t border-line pt-3">
          <VoteControl value={game.myVote} disabled={game.votesFrozen} onChange={onVote} />
          <VoteSummary
            groups={game.voteGroups}
            className="order-last basis-full sm:order-none sm:min-w-0 sm:flex-1 sm:basis-0"
          />
          <div className="ml-auto">
            <OwnToggle owned={game.owned} onToggle={onToggleOwned} />
          </div>
        </div>
      </div>
    </article>
  );
}
