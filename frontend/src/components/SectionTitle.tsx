export function SectionTitle({ children }: { children: string }) {
  return (
    <h2 className="px-1 pt-4 text-xs font-semibold tracking-wider text-subtle uppercase">
      {children}
    </h2>
  );
}
