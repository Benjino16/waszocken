import { useCallback } from "react";
import { useClipboard } from "./useClipboard";

/**
 * Opens the system share sheet on touch devices, otherwise copies the link.
 * `copied` is true for a moment after copying.
 */
export function useShareLink(link: string, title: string) {
  const { copied, copy } = useClipboard();

  const share = useCallback(async () => {
    const touch = window.matchMedia("(pointer: coarse)").matches;
    const data = { title, text: `What are we playing? Vote on “${title}”:`, url: link };
    if (touch && navigator.canShare?.(data)) {
      try {
        await navigator.share(data);
        return;
      } catch (err) {
        if (err instanceof DOMException && err.name === "AbortError") return;
      }
    }
    await copy(link);
  }, [copy, link, title]);

  return { share, copied };
}
