import { Check, Copy } from "lucide-react";
import { Button } from "./Button";

interface Props {
  link: string;
  copied: boolean;
  onCopy: () => void;
}

export function CopyLinkField({ link, copied, onCopy }: Props) {
  return (
    <div className="flex flex-col gap-2 sm:flex-row">
      <input
        readOnly
        value={link}
        aria-label="Invite link"
        onFocus={(e) => e.currentTarget.select()}
        className="h-11 min-w-0 flex-1 rounded-xl border border-line bg-surface-muted px-3.5 font-mono text-sm text-muted focus:outline-none"
      />
      <Button
        onClick={onCopy}
        icon={copied ? <Check className="size-4" /> : <Copy className="size-4" />}
      >
        {copied ? "Copied" : "Copy link"}
      </Button>
    </div>
  );
}
