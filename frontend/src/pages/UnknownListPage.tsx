import { Link2Off } from "lucide-react";
import { Button } from "../components/Button";
import { StatusScreen } from "../components/StatusScreen";
import { ThemeToggle } from "../components/ThemeToggle";
import { useTheme } from "../hooks/useTheme";

/** A list address (/l/<localId>) this browser does not know, e.g. copied to another device. */
export function UnknownListPage({ onGoHome }: { onGoHome: () => void }) {
  const { theme, step } = useTheme();
  return (
    <StatusScreen
      corner={<ThemeToggle theme={theme} onStep={step} />}
      icon={<Link2Off className="size-10" />}
      title="List not found on this device"
      text="This address only works in the browser that opened the list. Open the invite link to join it here."
      action={<Button onClick={onGoHome}>Create a new list</Button>}
    />
  );
}
