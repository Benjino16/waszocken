import { useCallback, useState } from "react";
import * as api from "../api";
import { errorMessage } from "../lib/errors";
import { browserRegion, regionName } from "../lib/regions";
import { updateStoredList } from "../lib/storage";
import type { CreatedList } from "../types";

export function useCreateList() {
  // Prices follow the browser's country; it can be changed in the settings.
  const [region] = useState(browserRegion);
  const [created, setCreated] = useState<CreatedList | null>(null);
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const create = useCallback(
    async (name: string) => {
      setCreating(true);
      setError(null);
      try {
        const result = await api.createList(name, region);
        updateStoredList(result.token, { name: result.list.name });
        setCreated(result);
      } catch (err) {
        setError(errorMessage(err));
      } finally {
        setCreating(false);
      }
    },
    [region],
  );

  return { create, created, creating, error, regionName: regionName(region) };
}
