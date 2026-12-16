export function formatPrice(cents: number, currency: string): string {
  return new Intl.NumberFormat(undefined, { style: "currency", currency }).format(cents / 100);
}

const dateFormat = new Intl.DateTimeFormat(undefined, {
  day: "numeric",
  month: "short",
  year: "numeric",
});

export function formatDate(iso: string): string {
  return dateFormat.format(new Date(iso));
}

/** Up to two initials, for covers and avatars without an image. */
export function initials(text: string): string {
  const words = text.split(/\s+/).filter((word) => /[\p{L}\p{N}]/u.test(word));
  return (
    words
      .slice(0, 2)
      // First code point, so emoji and other astral characters stay whole.
      // eslint-disable-next-line @typescript-eslint/no-misused-spread
      .map((word) => [...word.replace(/^[^\p{L}\p{N}]+/u, "")][0] ?? "")
      .join("")
      .toUpperCase()
  );
}
