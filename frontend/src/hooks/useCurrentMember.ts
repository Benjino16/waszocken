import { useCallback, useState } from "react";
import { getStoredList, updateStoredList } from "../lib/storage";
import type { Member } from "../types";

/** Who is using this browser, remembered per list. */
export function useCurrentMember(token: string, members: Member[]) {
  const [memberId, setMemberId] = useState(() => getStoredList(token).memberId);

  const select = useCallback(
    (id: number) => {
      updateStoredList(token, { memberId: id });
      setMemberId(id);
    },
    [token],
  );

  const clear = useCallback(() => {
    updateStoredList(token, { memberId: undefined });
    setMemberId(undefined);
  }, [token]);

  // A removed member has to choose again.
  const member = members.find((m) => m.id === memberId) ?? null;

  return { member, select, clear };
}
