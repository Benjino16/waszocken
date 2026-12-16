import { useCallback, useEffect, useRef, useState, type SubmitEvent } from "react";
import { errorMessage } from "../lib/errors";
import type { List, ListChanges } from "../types";

const SAVED_LABEL_MS = 2000;

/** Name and region of the list (UC-4). */
export function useListSettingsForm(
  list: List,
  updateList: (changes: ListChanges) => Promise<void>,
  onRegionChanged: () => void,
) {
  const [name, setName] = useState(list.name);
  const [region, setRegion] = useState(list.region);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const timer = useRef<number | undefined>(undefined);

  useEffect(() => () => window.clearTimeout(timer.current), []);

  const dirty = name.trim() !== list.name || region !== list.region;

  const submit = useCallback(
    async (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      setSaving(true);
      setError(null);
      try {
        const regionChanged = region !== list.region;
        await updateList({ name, region });
        if (regionChanged) onRegionChanged();
        setSaved(true);
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => setSaved(false), SAVED_LABEL_MS);
      } catch (err) {
        setError(errorMessage(err));
      } finally {
        setSaving(false);
      }
    },
    [list.region, name, onRegionChanged, region, updateList],
  );

  return {
    name,
    setName,
    region,
    setRegion,
    regionChanged: region !== list.region,
    submit,
    saving,
    saved,
    error,
    canSubmit: dirty && name.trim().length > 0,
  };
}
