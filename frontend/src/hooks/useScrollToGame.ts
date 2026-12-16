import { useCallback } from "react";
import { gameAnchorId } from "../lib/gameCard";

/**
 * Scrolls to a game's card. Uses scrollIntoView rather than `#game-1` links:
 * the list token lives in the URL fragment, which an anchor link would replace.
 */
export function useScrollToGame() {
  return useCallback((id: number) => {
    const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    document
      .getElementById(gameAnchorId(id))
      ?.scrollIntoView({ behavior: reduceMotion ? "auto" : "smooth", block: "start" });
  }, []);
}
