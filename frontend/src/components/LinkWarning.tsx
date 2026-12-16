import { TriangleAlert } from "lucide-react";

/** What everyone should know about invite links (UC-1). */
export function LinkWarning() {
  return (
    <p className="flex gap-2 rounded-xl bg-accent-soft px-3.5 py-2.5 text-sm text-fg">
      <TriangleAlert aria-hidden className="mt-0.5 size-4 shrink-0 text-accent" />
      <span>
        Anyone with the link can change everything, and the link can't be revoked. Lists are
        deleted after 12 months without activity.
      </span>
    </p>
  );
}
