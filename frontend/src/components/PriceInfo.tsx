import { CircleCheck } from "lucide-react";
import { formatPrice } from "../lib/format";
import type { Price } from "../types";

interface Props {
  /** null for manual entries, which have no price. */
  price: Price | null;
  allOwn: boolean;
}

export function PriceInfo({ price, allOwn }: Props) {
  if (allOwn) {
    return (
      <span className="inline-flex items-center gap-1 text-sm font-medium text-positive">
        <CircleCheck aria-hidden className="size-4" />
        Everyone owns it
      </span>
    );
  }
  if (!price) return null;

  switch (price.status) {
    case "loading":
      return <span className="animate-pulse text-sm text-subtle">Loading price …</span>;
    case "unavailable":
      return <span className="text-sm text-subtle">Not available</span>;
    case "free":
      return <span className="text-sm font-semibold">Free</span>;
    case "available":
      return (
        <span className="inline-flex flex-wrap items-center gap-x-2 gap-y-1">
          <span className="font-semibold tabular-nums">
            {formatPrice(price.final_cents, price.currency)}
          </span>
          {price.discount_percent > 0 && (
            <>
              <span className="rounded-md bg-deal px-1.5 py-0.5 text-xs font-bold text-deal-fg tabular-nums">
                −{price.discount_percent} %
              </span>
              <s className="text-sm text-subtle tabular-nums">
                {formatPrice(price.initial_cents, price.currency)}
              </s>
            </>
          )}
        </span>
      );
  }
}
