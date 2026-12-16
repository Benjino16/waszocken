import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { CenteredLayout } from "../components/CenteredLayout";
import { ErrorBanner } from "../components/ErrorBanner";
import { HomeButton } from "../components/HomeButton";
import { MemberPicker } from "../components/MemberPicker";
import { TextInput } from "../components/TextInput";
import { ThemeToggle } from "../components/ThemeToggle";
import { useJoin } from "../hooks/useJoin";
import { useTheme } from "../hooks/useTheme";
import type { Member } from "../types";

interface Props {
  listName: string;
  members: Member[];
  addMember: (name: string) => Promise<Member>;
  onSelect: (id: number) => void;
  onGoHome: () => void;
}

export function JoinPage({ listName, members, addMember, onSelect, onGoHome }: Props) {
  const join = useJoin(addMember, onSelect);
  const { theme, step: stepTheme } = useTheme();
  const hasMembers = members.length > 0;

  return (
    <CenteredLayout corner={<ThemeToggle theme={theme} onStep={stepTheme} />}>
      <div className="flex flex-col items-center gap-2 text-center">
        <HomeButton onClick={onGoHome} />
        <h1 className="mt-4 text-2xl font-semibold tracking-tight">{listName}</h1>
      </div>

      {hasMembers && (
        <Card className="flex flex-col gap-4">
          <h2 className="font-semibold">Who are you?</h2>
          <MemberPicker members={members} onSelect={onSelect} />
        </Card>
      )}

      <Card>
        <form className="flex flex-col gap-4" onSubmit={(e) => void join.submit(e)}>
          <h2 className="font-semibold">{hasMembers ? "New here?" : "What's your name?"}</h2>
          <TextInput
            id="member-name"
            label="Your name"
            hideLabel
            placeholder="Your name"
            value={join.name}
            onChange={(e) => join.setName(e.target.value)}
            maxLength={100}
            autoFocus={!hasMembers}
            autoComplete="nickname"
          />
          {join.error && <ErrorBanner message={join.error} />}
          <Button type="submit" loading={join.submitting} disabled={!join.canSubmit}>
            Join
          </Button>
        </form>
      </Card>
    </CenteredLayout>
  );
}
