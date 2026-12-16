import { Check, ChevronDown, Settings, Share2 } from "lucide-react";
import type { ReactNode } from "react";
import type { ThemeState } from "../types";
import { Avatar } from "./Avatar";
import { HeaderMenu } from "./HeaderMenu";
import { HomeButton } from "./HomeButton";
import { ThemeToggle } from "./ThemeToggle";

interface Props {
  listName: string;
  onGoHome: () => void;
  memberName: string;
  onSwitchMember: () => void;
  onShare: () => void;
  copied: boolean;
  onOpenSettings: () => void;
  theme: ThemeState;
  onStepTheme: () => void;
  /** The search box, below the title row. */
  children: ReactNode;
}

export function ListHeader({
  listName,
  onGoHome,
  memberName,
  onSwitchMember,
  onShare,
  copied,
  onOpenSettings,
  theme,
  onStepTheme,
  children,
}: Props) {
  return (
    <header className="sticky top-0 z-10 border-b border-line bg-bg/85 backdrop-blur-md">
      <div className="mx-auto flex max-w-2xl flex-col gap-3 px-4 lg:max-w-5xl pt-[max(0.75rem,env(safe-area-inset-top))] pb-3">
        <div className="flex items-center gap-2">
          <HomeButton onClick={onGoHome} iconOnly />
          <h1 className="min-w-0 flex-1 truncate text-lg font-semibold tracking-tight">
            {listName}
          </h1>

          {/* Phones get a single menu instead, to leave room for the list name. */}
          <div className="hidden shrink-0 items-center gap-2 sm:flex">
            <button
              type="button"
              onClick={onSwitchMember}
              title="Switch person"
              className="flex h-9 max-w-48 items-center gap-1.5 rounded-xl pr-2 pl-1 text-sm font-medium hover:bg-surface-muted"
            >
              <Avatar name={memberName} className="size-7 text-[11px]" />
              <span className="truncate">{memberName}</span>
              <ChevronDown aria-hidden className="size-4 shrink-0 text-subtle" />
              <span className="sr-only">– switch person</span>
            </button>

            <button
              type="button"
              onClick={onShare}
              aria-live="polite"
              className="inline-flex h-9 shrink-0 items-center gap-1.5 rounded-xl border border-line bg-surface px-3 text-sm font-medium hover:bg-surface-muted"
            >
              {copied ? (
                <Check aria-hidden className="size-4 text-positive" />
              ) : (
                <Share2 aria-hidden className="size-4" />
              )}
              <span>{copied ? "Copied" : "Share link"}</span>
            </button>

            <ThemeToggle theme={theme} onStep={onStepTheme} />

            <button
              type="button"
              onClick={onOpenSettings}
              aria-label="Settings"
              title="Settings"
              className="grid size-9 shrink-0 place-items-center rounded-xl text-muted hover:bg-surface-muted hover:text-fg"
            >
              <Settings aria-hidden className="size-5" />
            </button>
          </div>

          <div className="sm:hidden">
            <HeaderMenu
              memberName={memberName}
              onSwitchMember={onSwitchMember}
              onShare={onShare}
              copied={copied}
              onOpenSettings={onOpenSettings}
              theme={theme}
              onStepTheme={onStepTheme}
            />
          </div>
        </div>
        {children}
      </div>
    </header>
  );
}
