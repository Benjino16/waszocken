import type { TextareaHTMLAttributes } from "react";

interface Props extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  label: string;
}

export function TextArea({ label, id, className = "", ...rest }: Props) {
  return (
    <label className={`block ${className}`} htmlFor={id}>
      <span className="mb-1.5 block text-sm font-medium text-muted">{label}</span>
      <textarea
        id={id}
        rows={2}
        className="w-full resize-y rounded-xl border border-line bg-surface px-3.5 py-2.5 text-[16px] text-fg placeholder:text-subtle focus:border-accent focus:ring-4 focus:ring-ring focus:outline-none"
        {...rest}
      />
    </label>
  );
}
