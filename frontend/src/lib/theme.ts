// The color theme, applied as data-theme on <html> (see index.css).
//
// By default it follows the system, which counts as dark unless the system
// explicitly prefers light. The switcher steps from "system" to the other
// theme, then to the system's own one as an explicit pick, then back to
// "system". The pick is stored per browser. index.html applies the same rule
// before the app loads, so the page does not flash in the wrong colors.

import type { Theme, ThemeState } from "../types";

/** Keep in sync with the inline script in index.html. */
const STORAGE_KEY = "waszocken:theme";

const listeners = new Set<() => void>();
const systemLight = window.matchMedia("(prefers-color-scheme: light)");
let chosen: Theme | null = readChoice();
let state: ThemeState = computeState();

function readChoice(): Theme | null {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return stored === "light" || stored === "dark" ? stored : null;
  } catch {
    return null;
  }
}

function systemTheme(): Theme {
  return systemLight.matches ? "light" : "dark";
}

function other(theme: Theme): Theme {
  return theme === "dark" ? "light" : "dark";
}

function computeState(): ThemeState {
  return { mode: chosen ?? "system", theme: chosen ?? systemTheme() };
}

function apply(): void {
  state = computeState();
  document.documentElement.dataset.theme = state.theme;
  listeners.forEach((listener) => listener());
}

// Also set by index.html already; this covers the system having changed since.
document.documentElement.dataset.theme = state.theme;

// While on "system", follow it when it switches (e.g. at sunset).
systemLight.addEventListener("change", () => {
  if (chosen === null) apply();
});

/** A stable snapshot, for useSyncExternalStore. */
export function getThemeState(): ThemeState {
  return state;
}

/** System → the other theme → the system's theme, picked → system. */
export function stepTheme(): void {
  if (chosen === null) chosen = other(systemTheme());
  else if (chosen !== systemTheme()) chosen = other(chosen);
  else chosen = null;

  try {
    if (chosen === null) localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, chosen);
  } catch {
    // Not persisted; the theme still holds until the page is reloaded.
  }
  apply();
}

export function subscribeTheme(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
