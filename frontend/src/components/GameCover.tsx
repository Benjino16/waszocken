import { useImageFallback } from "../hooks/useImageFallback";
import { initials } from "../lib/format";

interface Props {
  title: string;
  src: string | null;
  className?: string;
}

/** Cover in Steam capsule format, or the title's initials as placeholder. */
export function GameCover({ title, src, className = "w-24 sm:w-36" }: Props) {
  const { showImage, onError } = useImageFallback(src);
  return (
    <div
      className={`aspect-[460/215] shrink-0 overflow-hidden rounded-lg bg-surface-muted ${className}`}
    >
      {showImage && src ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          referrerPolicy="no-referrer"
          onError={onError}
          className="size-full object-cover"
        />
      ) : (
        <div
          aria-hidden
          className="grid size-full place-items-center bg-gradient-to-br from-accent-soft to-surface-muted font-semibold text-accent"
        >
          {initials(title)}
        </div>
      )}
    </div>
  );
}
