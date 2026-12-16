import { CircleAlert, SearchX } from "lucide-react";
import { Button } from "../components/Button";
import { Spinner } from "../components/Spinner";
import { StatusScreen } from "../components/StatusScreen";
import { ThemeToggle } from "../components/ThemeToggle";
import { useCurrentMember } from "../hooks/useCurrentMember";
import { useListSession } from "../hooks/useListSession";
import { useTheme } from "../hooks/useTheme";
import { JoinPage } from "./JoinPage";
import { ListPage } from "./ListPage";

interface Props {
  token: string;
  onGoHome: () => void;
}

/** Opened invite link: asks who you are, then shows the list. */
export function ListScreen({ token, onGoHome }: Props) {
  const session = useListSession(token);
  const current = useCurrentMember(token, session.members);
  const { theme, step: stepTheme } = useTheme();
  const corner = <ThemeToggle theme={theme} onStep={stepTheme} />;

  switch (session.status) {
    case "loading":
      return (
        <StatusScreen
          icon={<Spinner className="size-7" />}
          title="Loading list …"
          corner={corner}
        />
      );
    case "not_found":
      return (
        <StatusScreen
          corner={corner}
          icon={<SearchX className="size-10" />}
          title="List not found"
          text="The link is invalid or the list has been deleted."
          action={<Button onClick={onGoHome}>Create a new list</Button>}
        />
      );
    case "error":
      return (
        <StatusScreen
          corner={corner}
          icon={<CircleAlert className="size-10" />}
          title="That didn't work"
          text={session.error ?? undefined}
          action={<Button onClick={session.retry}>Try again</Button>}
        />
      );
    case "ready":
      if (!session.list) return null;
      return current.member ? (
        <ListPage
          token={token}
          list={session.list}
          members={session.members}
          member={current.member}
          onSwitchMember={current.clear}
          onGoHome={onGoHome}
          settings={session}
        />
      ) : (
        <JoinPage
          listName={session.list.name}
          members={session.members}
          addMember={session.addMember}
          onSelect={current.select}
          onGoHome={onGoHome}
        />
      );
  }
}
