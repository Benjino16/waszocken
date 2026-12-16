import { Monitor, Moon, Sun } from "lucide-react";
import type { ThemeState } from "../types";

/** Icon and wording for the current theme, shared with the header menu. */
export function themeDisplay(theme: ThemeState) {
  const Icon = theme.mode === "system" ? Monitor : theme.mode === "dark" ? Moon : Sun;
  const label = theme.mode === "system" ? `system (${theme.theme})` : theme.mode;
  return { Icon, label };
}
