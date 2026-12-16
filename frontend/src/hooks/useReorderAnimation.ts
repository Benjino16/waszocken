import { useCallback, useLayoutEffect, useRef } from "react";

const DURATION_MS = 350;
/** Items hold their old place this long first, so the click's effect is seen in place. */
const DELAY_MS = 300;

/**
 * Slides items to their new place when their order changes, e.g. after a vote
 * moves a game up (FLIP: measure before, measure after, animate the offset).
 * Items that move between lists animate too, as long as their key stays.
 */
export function useReorderAnimation(keys: readonly number[]) {
  const nodes = useRef(new Map<number, HTMLElement>());
  const before = useRef<Map<number, DOMRect> | null>(null);
  const order = keys.join(",");
  const lastOrder = useRef(order);

  // Measured while rendering, the only point where the DOM still shows the old order.
  /* eslint-disable react-hooks/refs -- deliberate, see above; nothing rendered depends on it */
  if (order !== lastOrder.current) {
    lastOrder.current = order;
    before.current = new Map(
      [...nodes.current].map(([key, node]) => [key, node.getBoundingClientRect()]),
    );
  }
  /* eslint-enable react-hooks/refs */

  useLayoutEffect(() => {
    const rects = before.current;
    before.current = null;
    if (!rects || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    for (const [key, node] of nodes.current) {
      const old = rects.get(key);
      if (!old) continue;
      const dy = old.top - node.getBoundingClientRect().top;
      if (Math.abs(dy) < 1) continue;
      node.animate([{ transform: `translateY(${dy}px)` }, { transform: "none" }], {
        duration: DURATION_MS,
        delay: DELAY_MS,
        fill: "backwards",
        easing: "cubic-bezier(0.2, 0, 0, 1)",
      });
    }
  }, [order]);

  /** Ref callback for the item with the given key. */
  return useCallback(
    (key: number) => (node: HTMLElement | null) => {
      if (!node) return;
      nodes.current.set(key, node);
      return () => {
        if (nodes.current.get(key) === node) nodes.current.delete(key);
      };
    },
    [],
  );
}
