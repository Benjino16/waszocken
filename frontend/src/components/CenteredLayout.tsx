import type { ReactNode } from "react";

interface Props {
  /** Shown in the top right corner, e.g. the theme switcher. */
  corner?: ReactNode;
  children: ReactNode;
}

/** Narrow, centered column for the start and join screens. */
export function CenteredLayout({ corner, children }: Props) {
  return (
    <>
      {corner && (
        <div className="fixed top-[max(0.75rem,env(safe-area-inset-top))] right-3 z-10">
          {corner}
        </div>
      )}
      <main className="mx-auto flex min-h-dvh w-full max-w-md flex-col justify-center gap-8 px-4 py-14 sm:py-16">
        {children}
      </main>
    </>
  );
}
