import type { ReactNode } from "react";
import { CenteredLayout } from "./CenteredLayout";

interface Props {
  icon: ReactNode;
  title: string;
  text?: string;
  action?: ReactNode;
  corner?: ReactNode;
}

/** Full-screen message: loading, list not found, connection problems. */
export function StatusScreen({ icon, title, text, action, corner }: Props) {
  return (
    <CenteredLayout corner={corner}>
      <div className="flex flex-col items-center gap-3 text-center">
        <div className="text-subtle">{icon}</div>
        <h1 className="text-lg font-semibold">{title}</h1>
        {text && <p className="text-muted">{text}</p>}
        {action && <div className="mt-2">{action}</div>}
      </div>
    </CenteredLayout>
  );
}
