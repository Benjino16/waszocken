/**
 * Turns user input into a link the backend accepts (http/https only), or
 * null if blank. "example.com/x.png" gets "https://" in front; anything else
 * is passed on as typed and rejected by the backend (`url_invalid`).
 */
export function normalizeUrl(value: string): string | null {
  const trimmed = value.trim();
  if (!trimmed) return null;
  if (/^[a-z][a-z\d+.-]*:/i.test(trimmed)) return trimmed;
  return `https://${trimmed}`;
}

/** Whether the input is a usable image URL for a preview. */
export function previewableUrl(value: string): string | null {
  const url = normalizeUrl(value);
  if (!url) return null;
  try {
    const parsed = new URL(url);
    return (parsed.protocol === "https:" || parsed.protocol === "http:") &&
      parsed.hostname.includes(".")
      ? parsed.href
      : null;
  } catch {
    return null;
  }
}
