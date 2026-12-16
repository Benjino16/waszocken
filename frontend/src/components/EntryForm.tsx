import type { SubmitEvent } from "react";
import type { ManualEntryDraft } from "../types";
import { Button } from "./Button";
import { ErrorBanner } from "./ErrorBanner";
import { GameCover } from "./GameCover";
import { TextArea } from "./TextArea";
import { TextInput } from "./TextInput";

interface Props {
  draft: ManualEntryDraft;
  onChange: (field: keyof ManualEntryDraft, value: string) => void;
  /** Valid cover URL to preview, or null. */
  coverPreview: string | null;
  /** Steam games: title, cover and link come from the provider. */
  noteOnly?: boolean;
  intro?: string;
  submitLabel: string;
  error: string | null;
  submitting: boolean;
  canSubmit: boolean;
  onSubmit: (event: SubmitEvent<HTMLFormElement>) => void;
  onCancel: () => void;
}

const URL_INPUT = {
  inputMode: "url",
  autoCapitalize: "off",
  autoCorrect: "off",
  spellCheck: false,
} as const;

export function EntryForm({
  draft,
  onChange,
  coverPreview,
  noteOnly = false,
  intro,
  submitLabel,
  error,
  submitting,
  canSubmit,
  onSubmit,
  onCancel,
}: Props) {
  return (
    <form className="flex flex-col gap-4" onSubmit={onSubmit}>
      {intro && <p className="-mt-2 text-sm text-muted">{intro}</p>}

      {noteOnly ? (
        <div className="flex items-center gap-3 rounded-xl bg-surface-muted p-2.5">
          <GameCover title={draft.title} src={coverPreview} className="w-[88px]" />
          <div className="min-w-0">
            <p className="truncate font-medium">{draft.title}</p>
            <p className="text-xs text-muted">Title, cover and link come from Steam.</p>
          </div>
        </div>
      ) : (
        <>
          <TextInput
            id="entry-title"
            label="Title"
            value={draft.title}
            onChange={(e) => onChange("title", e.target.value)}
            maxLength={200}
            required
            autoFocus
          />

          <div className="flex items-end gap-3">
            <TextInput
              id="entry-cover"
              label="Image URL (optional)"
              className="min-w-0 flex-1"
              placeholder="https://…/image.jpg"
              value={draft.coverUrl}
              onChange={(e) => onChange("coverUrl", e.target.value)}
              {...URL_INPUT}
            />
            <GameCover title={draft.title || "?"} src={coverPreview} className="mb-0.5 w-[88px]" />
          </div>

          <p className="-mt-2 text-xs text-subtle">
            Shown as the card's background – ideally a wide image without text.
          </p>

          <TextInput
            id="entry-link"
            label="Link (optional)"
            placeholder="https://…"
            value={draft.linkUrl}
            onChange={(e) => onChange("linkUrl", e.target.value)}
            {...URL_INPUT}
          />
        </>
      )}

      <TextArea
        id="entry-note"
        label={noteOnly ? "Note" : "Note (optional)"}
        placeholder="e.g. co-op campaign only"
        maxLength={500}
        value={draft.note}
        onChange={(e) => onChange("note", e.target.value)}
        autoFocus={noteOnly}
      />

      {error && <ErrorBanner message={error} />}

      <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        <Button variant="ghost" onClick={onCancel}>
          Cancel
        </Button>
        <Button type="submit" loading={submitting} disabled={!canSubmit}>
          {submitLabel}
        </Button>
      </div>
    </form>
  );
}
