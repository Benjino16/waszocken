import { useSyncExternalStore } from "react";
import { getThemeState, stepTheme, subscribeTheme } from "../lib/theme";

/** The current theme, shared by every switcher on the page. */
export function useTheme() {
  const theme = useSyncExternalStore(subscribeTheme, getThemeState);
  return { theme, step: stepTheme };
}
