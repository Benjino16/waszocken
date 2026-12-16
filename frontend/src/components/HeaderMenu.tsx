import { Check, Menu, Settings, Share2, X } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import type { ThemeState } from "../types";
import { Avatar } from "./Avatar";
import { themeDisplay } from "./themeDisplay";

interface Props {
  memberName: string;
  onSwitchMember: () => void;
  onShare: () => void;
  copied: boolean;
  onOpenSettings: () => void;
  theme: ThemeState;
  onStepTheme: () => void;
}

/**
 * The header actions folded into one menu, for phones. Sharing and the theme
 * keep the menu open so their feedback stays visible.
 */
export function HeaderMenu({
  memberName,
  onSwitchMember,
  onShare,
  copied,
  onOpenSettings,
  theme,
  onStepTheme,
}: Props) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const { Icon: ThemeIcon, label: themeLabel } = themeDisplay(theme);

  // Buttons do not take focus on tap in Safari, so close on outside pointer
  // presses rather than on blur.
  useEffect(() => {
    if (!open) return;
    const onPointerDown = (e: PointerEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [open]);

  const closeThen = (action: () => void) => () => {
    setOpen(false);
    action();
  };

  return (
    <div ref={ref} className="relative shrink-0">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-label="Menu"
        aria-expanded={open}
        aria-haspopup="menu"
        className="flex h-9 items-center gap-1 rounded-xl pr-2 pl-1 text-muted hover:bg-surface-muted hover:text-fg"
      >
        <Avatar name={memberName} className="size-7 text-[11px]" />
        {open ? <X aria-hidden className="size-5" /> : <Menu aria-hidden className="size-5" />}
      </button>

      {open && (
        <div
          role="menu"
          className="absolute top-full right-0 z-20 mt-2 w-60 rounded-xl border border-line bg-surface py-1 shadow-lg"
        >
          <MenuItem onClick={closeThen(onSwitchMember)}>
            <Avatar name={memberName} className="size-6 text-[10px]" />
            <span className="min-w-0 flex-1 truncate">
              {memberName}
              <span className="block text-xs text-subtle">Switch person</span>
            </span>
          </MenuItem>
          <MenuItem onClick={onShare}>
            {copied ? (
              <Check aria-hidden className="size-[18px] text-positive" />
            ) : (
              <Share2 aria-hidden className="size-[18px] text-muted" />
            )}
            <span aria-live="polite">{copied ? "Copied" : "Share link"}</span>
          </MenuItem>
          <MenuItem onClick={onStepTheme}>
            <ThemeIcon aria-hidden className="size-[18px] text-muted" />
            <span>
              Theme: <span className="capitalize">{themeLabel}</span>
            </span>
          </MenuItem>
          <MenuItem onClick={closeThen(onOpenSettings)}>
            <Settings aria-hidden className="size-[18px] text-muted" />
            <span>Settings</span>
          </MenuItem>
        </div>
      )}
    </div>
  );
}

function MenuItem({ onClick, children }: { onClick: () => void; children: ReactNode }) {
  return (
    <button
      type="button"
      role="menuitem"
      onClick={onClick}
      className="flex w-full items-center gap-3 px-3 py-2.5 text-left text-sm hover:bg-surface-muted"
    >
      {children}
    </button>
  );
}
