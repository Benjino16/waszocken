import { CircleAlert, X } from "lucide-react";

interface Props {
  message: string;
  onDismiss?: () => void;
}

export function ErrorBanner({ message, onDismiss }: Props) {
  return (
    <div
      role="alert"
      className="flex items-start gap-2 rounded-xl bg-negative-soft px-3.5 py-2.5 text-sm text-negative"
    >
      <CircleAlert aria-hidden className="mt-0.5 size-4 shrink-0" />
      <p className="flex-1">{message}</p>
      {onDismiss && (
        <button type="button" onClick={onDismiss} aria-label="Close" className="-m-1 p-1">
          <X aria-hidden className="size-4" />
        </button>
      )}
    </div>
  );
}
