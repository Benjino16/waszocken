import { ArrowRight } from "lucide-react";
import { useState } from "react";
import { Button } from "../components/Button";
import { Card } from "../components/Card";
import { CenteredLayout } from "../components/CenteredLayout";
import { CopyLinkField } from "../components/CopyLinkField";
import { ErrorBanner } from "../components/ErrorBanner";
import { LinkWarning } from "../components/LinkWarning";
import { MyLists } from "../components/MyLists";
import { Logo } from "../components/Logo";
import { TextInput } from "../components/TextInput";
import { ThemeToggle } from "../components/ThemeToggle";
import { useClipboard } from "../hooks/useClipboard";
import { useCreateList } from "../hooks/useCreateList";
import { useMyLists } from "../hooks/useMyLists";
import { useTheme } from "../hooks/useTheme";
import { inviteLink } from "../lib/links";

interface Props {
  onOpenList: (token: string) => void;
  onOpenStoredList: (localId: string) => void;
}

export function StartPage({ onOpenList, onOpenStoredList }: Props) {
  const [name, setName] = useState("");
  const { create, created, creating, error, regionName } = useCreateList();
  const { copied, copy } = useClipboard();
  const { theme, step: stepTheme } = useTheme();
  const myLists = useMyLists();

  return (
    <CenteredLayout corner={<ThemeToggle theme={theme} onStep={stepTheme} />}>
      <div className="flex flex-col items-center gap-3 text-center">
        <Logo large />
        <p className="text-muted">What are we playing next? Collect games, vote, done.</p>
      </div>

      {created ? (
        <Card className="flex flex-col gap-4">
          <div>
            <h1 className="text-lg font-semibold">“{created.list.name}” is ready 🎉</h1>
            <p className="mt-1 text-sm text-muted">Send the link to your group.</p>
          </div>
          <CopyLinkField
            link={inviteLink(created.token)}
            copied={copied}
            onCopy={() => void copy(inviteLink(created.token))}
          />
          <LinkWarning />
          <Button
            variant="secondary"
            onClick={() => onOpenList(created.token)}
            icon={<ArrowRight className="size-4" />}
          >
            Open list
          </Button>
        </Card>
      ) : (
        <Card>
          <form
            className="flex flex-col gap-4"
            onSubmit={(e) => {
              e.preventDefault();
              void create(name);
            }}
          >
            <TextInput
              id="list-name"
              label="List name"
              placeholder="e.g. Friday night crew"
              value={name}
              onChange={(e) => setName(e.target.value)}
              maxLength={100}
              autoFocus
              required
            />
            {error && <ErrorBanner message={error} />}
            <Button type="submit" loading={creating} disabled={!name.trim()}>
              Create link
            </Button>
            <p className="text-center text-xs text-subtle">
              No login, no account – just a link.
              <br />
              Prices for {regionName}, changeable in the list's settings.
            </p>
          </form>
        </Card>
      )}

      {!created && myLists.lists.length > 0 && (
        <MyLists
          lists={myLists.lists}
          confirmingId={myLists.confirmingId}
          onOpen={onOpenStoredList}
          onAskForget={myLists.askForget}
          onForget={myLists.forget}
          onCancel={myLists.cancel}
        />
      )}
    </CenteredLayout>
  );
}
