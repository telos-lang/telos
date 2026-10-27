import type { ApiSymbol } from "~/schema/api-docs";
import { apiHrefForEntityKey, apiSymbolForEntityKey } from "~/lib/bundle";

/** Renders semantic hierarchy links across every package in the loaded collection. */
export function ApiRelationships({ symbol }: { symbol: ApiSymbol }) {
  const inheritance = symbol.relationships.find((relationship) => relationship.kind === "inherits");
  const superclassHref = inheritance?.targetEntityKey ? apiHrefForEntityKey(inheritance.targetEntityKey) : undefined;
  const conformances = symbol.relationships
    .filter((relationship) => relationship.kind === "conformsTo")
    .map((relationship) => ({
      label: relationship.target,
      href: relationship.targetEntityKey ? apiHrefForEntityKey(relationship.targetEntityKey) : undefined,
    }));
  const subclasses = symbol.subclassEntityKeys.map((identityKey, index) => ({
    label: apiSymbolForEntityKey(identityKey)?.symbol.name ?? symbol.subclasses[index] ?? identityKey,
    href: apiHrefForEntityKey(identityKey),
    identityKey,
  }));
  const implementedBy = symbol.implementedByEntityKeys.map((identityKey, index) => ({
    label: apiSymbolForEntityKey(identityKey)?.symbol.name ?? symbol.implementedBy[index] ?? identityKey,
    href: apiHrefForEntityKey(identityKey),
    identityKey,
  }));

  return (
    <>
      {symbol.superclass && (
        <div className="mt-1 text-sm text-muted-foreground">
          Extends:{" "}
          {superclassHref ? (
            <a href={superclassHref} className="font-mono text-primary hover:underline">{symbol.superclass}</a>
          ) : (
            <span className="font-mono text-foreground">{symbol.superclass}</span>
          )}
        </div>
      )}
      {symbol.conformances.length > 0 && (
        <div className="mt-1 text-sm text-muted-foreground">
          Conforms to:{" "}
          {(conformances.length > 0 ? conformances : symbol.conformances.map((label) => ({ label, href: undefined }))).map((conformance, index) => (
            <span key={conformance.label + index}>
              {index > 0 && ", "}
              {conformance.href ? (
                <a href={conformance.href} className="font-mono text-primary hover:underline">{conformance.label}</a>
              ) : (
                <span className="font-mono text-foreground">{conformance.label}</span>
              )}
            </span>
          ))}
        </div>
      )}
      {symbol.subclasses.length > 0 && (
        <div className="mt-1 text-sm text-muted-foreground">
          Subclasses:{" "}
          {(subclasses.length > 0 ? subclasses : symbol.subclasses.map((label, index) => ({ label, href: undefined, identityKey: label + index }))).map((subclass, index) => (
            <span key={subclass.identityKey}>
              {index > 0 && ", "}
              {subclass.href ? (
                <a href={subclass.href} className="font-mono text-primary hover:underline">{subclass.label}</a>
              ) : (
                <span className="font-mono text-foreground">{subclass.label}</span>
              )}
            </span>
          ))}
        </div>
      )}
      {symbol.implementedBy.length > 0 && (
        <div className="mt-1 text-sm text-muted-foreground">
          Implemented by:{" "}
          {(implementedBy.length > 0 ? implementedBy : symbol.implementedBy.map((label, index) => ({ label, href: undefined, identityKey: label + index }))).map((implementer, index) => (
            <span key={implementer.identityKey}>
              {index > 0 && ", "}
              {implementer.href ? (
                <a href={implementer.href} className="font-mono text-primary hover:underline">{implementer.label}</a>
              ) : (
                <span className="font-mono text-foreground">{implementer.label}</span>
              )}
            </span>
          ))}
        </div>
      )}
    </>
  );
}
