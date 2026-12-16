import { useCallback, useState } from "react";

/** Whether an image failed to load, so a placeholder can be shown instead. */
export function useImageFallback(src: string | null) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null);
  const onError = useCallback(() => setFailedSrc(src), [src]);
  return { showImage: Boolean(src) && failedSrc !== src, onError };
}
