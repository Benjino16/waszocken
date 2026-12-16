import { useCallback, useState, type SubmitEvent } from "react";
import { EMPTY_DRAFT } from "../lib/entryDraft";
import { errorMessage } from "../lib/errors";
import { previewableUrl } from "../lib/url";
import type { ManualEntryDraft } from "../types";
import { useDebouncedValue } from "./useDebouncedValue";

const PREVIEW_DEBOUNCE_MS = 400;

/** State of an entry form dialog, for creating as well as editing. */
export function useEntryForm(
  save: (draft: ManualEntryDraft) => Promise<void>,
  onSaved?: () => void,
) {
  const [isOpen, setOpen] = useState(false);
  const [draft, setDraft] = useState<ManualEntryDraft>(EMPTY_DRAFT);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const coverPreview = useDebouncedValue(previewableUrl(draft.coverUrl), PREVIEW_DEBOUNCE_MS);

  const open = useCallback((initial: Partial<ManualEntryDraft> = {}) => {
    setDraft({ ...EMPTY_DRAFT, ...initial });
    setError(null);
    setOpen(true);
  }, []);

  const close = useCallback(() => setOpen(false), []);

  const setField = useCallback((field: keyof ManualEntryDraft, value: string) => {
    setDraft((current) => ({ ...current, [field]: value }));
  }, []);

  const submit = useCallback(
    async (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      setSubmitting(true);
      setError(null);
      try {
        await save(draft);
        setOpen(false);
        onSaved?.();
      } catch (err) {
        setError(errorMessage(err));
      } finally {
        setSubmitting(false);
      }
    },
    [draft, onSaved, save],
  );

  return {
    isOpen,
    open,
    close,
    draft,
    setField,
    submit,
    submitting,
    error,
    coverPreview,
    canSubmit: draft.title.trim().length > 0,
  };
}
