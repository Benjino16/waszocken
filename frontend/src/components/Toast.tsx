import { ErrorBanner } from "./ErrorBanner";

/** Error from an action on the list, floating above the content. */
export function Toast({ message, onDismiss }: { message: string; onDismiss: () => void }) {
  return (
    <div className="fixed inset-x-0 bottom-0 z-30 mx-auto max-w-2xl px-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
      <div className="rounded-xl bg-surface shadow-lg">
        <ErrorBanner message={message} onDismiss={onDismiss} />
      </div>
    </div>
  );
}
