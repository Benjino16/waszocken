import { useMemo } from "react";
import { toGameCard } from "../lib/gameCard";
import type { EntryView, Member } from "../types";

/** Splits the backend's order into open and played games, as card models. */
export function useGameCards(entries: EntryView[] | null, members: Member[], memberId: number) {
  return useMemo(() => {
    const all = entries ?? [];
    const cards = all.map((entry) => toGameCard(entry, members, memberId));
    return {
      open: cards.filter((card) => !card.votesFrozen),
      played: cards.filter((card) => card.votesFrozen),
      listedIds: new Set(all.flatMap((entry) => entry.external_id ?? [])),
    };
  }, [entries, members, memberId]);
}
