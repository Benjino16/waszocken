import type { InputHTMLAttributes } from "react";

interface Props extends InputHTMLAttributes<HTMLInputElement> {
  label: string;
  /** Visually hide the label (it stays available to screen readers). */
  hideLabel?: boolean;
}

export function TextInput({ label, hideLabel = false, id, className = "", ...rest }: Props) {
  return (
    <label className={`block ${className}`} htmlFor={id}>
      <span className={hideLabel ? "sr-only" : "mb-1.5 block text-sm font-medium text-muted"}>
        {label}
      </span>
      <input
        id={id}
        className="h-11 w-full rounded-xl border border-line bg-surface px-3.5 text-[16px] text-fg placeholder:text-subtle focus:border-accent focus:ring-4 focus:ring-ring focus:outline-none"
        {...rest}
      />
    </label>
  );
}
