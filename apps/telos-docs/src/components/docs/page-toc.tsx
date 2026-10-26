export interface TocItem { id: string; label: string }

/** "On this page": plain in-page anchors, usable without scripting. Hidden below xl. */
export function PageToc({ items }: { items: TocItem[] }) {
  if (items.length < 2) return null;
  return (
    <nav aria-label="On this page" className="sticky top-20 hidden w-52 shrink-0 self-start text-sm xl:block">
      <p className="mb-2 text-xs font-semibold uppercase tracking-wide text-muted-foreground">On this page</p>
      <ul className="space-y-1.5 border-l">
        {items.map((item) => (
          <li key={item.id}><a href={`#${item.id}`} className="-ml-px block border-l border-transparent pl-3 text-muted-foreground hover:border-foreground hover:text-foreground">{item.label}</a></li>
        ))}
      </ul>
    </nav>
  );
}
