import { apiHrefForEntityKey } from "~/lib/bundle";
import { usePackageView } from "./package-context";

type Reference = {
  label: string;
  target?: string;
  targetEntityKey?: string;
  url?: string;
};

/** Renders authored references, resolving semantic targets across the package collection. */
export function DocumentationReferences({ references, title }: { references: Reference[]; title?: string }) {
  const view = usePackageView();
  if (references.length === 0) return null;

  return (
    <section className={title ? "mt-4" : undefined}>
      {title && <h3 className="mb-1 text-sm font-medium">{title}</h3>}
      <ul className="space-y-1 text-sm">
        {references.map((reference, index) => {
          const entityHref = reference.targetEntityKey ? apiHrefForEntityKey(reference.targetEntityKey, view.basePath) : undefined;
          const localHref = reference.target && view.symbolsById.has(reference.target)
            ? `${view.basePath}/api/${encodeURIComponent(reference.target)}`
            : undefined;
          const href = entityHref ?? localHref;
          const external = !href && reference.url && /^https?:\/\//i.test(reference.url) ? reference.url : undefined;

          return (
            <li key={`${reference.label}-${index}`}>
              {href ? (
                <a href={href} className="font-mono text-primary hover:underline">{reference.label}</a>
              ) : external ? (
                <a href={external} rel="noopener noreferrer" target="_blank" className="text-primary hover:underline">{reference.label}</a>
              ) : (
                <span>{reference.label}</span>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
