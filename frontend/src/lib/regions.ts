// Regions (ISO 3166-1 alpha-2) for prices. Browsers have no list of
// countries, but Intl.DisplayNames knows a name for every valid code, so the
// list is built by asking it about all two-letter codes.

/** Used when the browser's language says nothing about a country. */
const FALLBACK_REGION = "US";

/**
 * Codes browsers name that are not countries (EU, UN, pseudo locales, ...)
 * or not ISO 3166-1 codes (exceptionally reserved ones like the Canary Islands).
 */
const EXCLUDED = new Set([
  "EU",
  "EZ",
  "UN",
  "QO",
  "XA",
  "XB",
  "ZZ",
  "AC",
  "CP",
  "CQ",
  "DG",
  "EA",
  "IC",
  "TA",
]);

const LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

let cache: { code: string; label: string }[] | null = null;

function names(): Intl.DisplayNames | null {
  try {
    return new Intl.DisplayNames(["en"], { type: "region", fallback: "none" });
  } catch {
    return null;
  }
}

/** All countries, sorted by their English name. */
function allRegions(): { code: string; label: string }[] {
  if (cache) return cache;
  const display = names();
  const regions: { code: string; label: string }[] = [];
  for (const a of LETTERS) {
    for (const b of LETTERS) {
      const code = a + b;
      if (EXCLUDED.has(code)) continue;
      const label = display?.of(code);
      // Deprecated aliases (e.g. DD for Germany) map to another code.
      if (label && label !== code && new Intl.Locale(`und-${code}`).region === code) {
        regions.push({ code, label });
      }
    }
  }
  cache = regions.sort((x, y) => x.label.localeCompare(y.label, "en"));
  return cache;
}

export function regionName(code: string): string {
  return allRegions().find((r) => r.code === code)?.label ?? code;
}

/** All countries, plus the current one if it is not among them. */
export function regionOptions(current: string): { code: string; label: string }[] {
  const regions = allRegions();
  return regions.some((r) => r.code === current)
    ? regions
    : [{ code: current, label: current }, ...regions];
}

/** The country of the browser's preferred language, e.g. "de-AT" → AT, "de" → DE. */
export function browserRegion(): string {
  const valid = new Set(allRegions().map((r) => r.code));
  const languages = navigator.languages.length > 0 ? navigator.languages : [navigator.language];
  for (const language of languages) {
    try {
      const region = new Intl.Locale(language).maximize().region;
      if (region && valid.has(region)) return region;
    } catch {
      // Not a valid language tag; try the next one.
    }
  }
  return FALLBACK_REGION;
}
