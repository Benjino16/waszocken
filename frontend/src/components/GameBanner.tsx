import type { ReactNode } from "react";
import { useImageFallback } from "../hooks/useImageFallback";

interface Props {
  src: string | null;
  /** Played games are shown in grayscale. */
  muted?: boolean;
  /** Content on top of the darkened image. */
  children: ReactNode;
}

/** The game's cover as darkened background, with white content on top. */
export function GameBanner({ src, muted = false, children }: Props) {
  const { showImage, onError } = useImageFallback(src);
  return (
    <div className="relative isolate overflow-hidden bg-gradient-to-br from-[#4338ca] to-[#111827] text-white">
      {showImage && src && (
        <img
          src={src}
          alt=""
          loading="lazy"
          referrerPolicy="no-referrer"
          onError={onError}
          className={`absolute inset-0 -z-10 size-full object-cover ${muted ? "grayscale" : ""}`}
        />
      )}
      {/* Dark at the bottom left, where the title sits; untouched at the top right. */}
      <div
        aria-hidden
        className="absolute inset-0 -z-10 bg-gradient-to-tr from-black/90 from-5% via-black/50 via-30% to-transparent"
      />
      {children}
    </div>
  );
}
