import { useCallback, useState } from "react";
import { formatDate } from "../lib/format";
import { forgetList, storedLists } from "../lib/storage";
import type { SavedList } from "../types";

function load(): SavedList[] {
  return storedLists().map((list) => ({
    localId: list.localId,
    name: list.name ?? null,
    openedLabel: list.openedAt
      ? `Opened ${formatDate(new Date(list.openedAt).toISOString())}`
      : "Not opened yet",
  }));
}

/** "Your lists": the lists this browser knows (UC-3), with forgetting after a confirmation. */
export function useMyLists() {
  const [lists, setLists] = useState(load);
  const [confirmingId, setConfirmingId] = useState<string | null>(null);

  const forget = useCallback((localId: string) => {
    forgetList(localId);
    setLists(load());
    setConfirmingId(null);
  }, []);

  const cancel = useCallback(() => setConfirmingId(null), []);

  return { lists, confirmingId, askForget: setConfirmingId, cancel, forget };
}
