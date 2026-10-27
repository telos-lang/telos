import type { ApiSymbol, Relationship } from "~/schema/api-docs";
import { apiHrefForEntityKey, apiSymbolForEntityKey } from "~/lib/bundle";

/** Renders links projected from typed relationship endpoints. */
export function ApiRelationships({ symbol, relationships }: { symbol: ApiSymbol; relationships: readonly Relationship[] }) {
  const outgoing = relationships.filter((edge) => edge.sourceEntityKey === symbol.identityKey);
  const incoming = relationships.filter((edge) => edge.targetEntityKey === symbol.identityKey);
  const rows = [
    ...outgoing.filter((edge) => edge.kind === "inherits").map((edge) => ({ title: "Superclass", key: edge.targetEntityKey, label: edge.target })),
    ...outgoing.filter((edge) => edge.kind === "conformsTo").map((edge) => ({ title: "Conforms to", key: edge.targetEntityKey, label: edge.target })),
    ...incoming.filter((edge) => edge.kind === "inherits").map((edge) => ({ title: "Subclasses", key: edge.sourceEntityKey, label: edge.source })),
    ...incoming.filter((edge) => edge.kind === "conformsTo").map((edge) => ({ title: "Implemented by", key: edge.sourceEntityKey, label: edge.source })),
  ];
  return rows.length > 0 ? (
    <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-6 gap-y-1 text-sm">
      {rows.map(({ title, key, label }, index) => {
        const name = apiSymbolForEntityKey(key)?.symbol.name ?? label;
        const href = apiHrefForEntityKey(key);
        return <div className="contents" key={`${title}:${key}:${index}`}>
          <dt className="text-muted-foreground">{title}</dt>
          <dd>{href ? <a href={href} className="font-mono text-primary hover:underline">{name}</a> : <span className="font-mono">{name}</span>}</dd>
        </div>;
      })}
    </dl>
  ) : null;
}
