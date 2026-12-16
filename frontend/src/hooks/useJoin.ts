import { useCallback, useState, type SubmitEvent } from "react";
import { errorMessage } from "../lib/errors";
import type { Member } from "../types";

/** The "New here?" form: creates a member and selects it. */
export function useJoin(
  addMember: (name: string) => Promise<Member>,
  select: (id: number) => void,
) {
  const [name, setName] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = useCallback(
    async (event: SubmitEvent<HTMLFormElement>) => {
      event.preventDefault();
      setSubmitting(true);
      setError(null);
      try {
        const member = await addMember(name);
        select(member.id);
      } catch (err) {
        setError(errorMessage(err));
        setSubmitting(false);
      }
    },
    [addMember, name, select],
  );

  return { name, setName, submit, submitting, error, canSubmit: name.trim().length > 0 };
}
