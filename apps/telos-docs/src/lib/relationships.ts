import type { ApiSymbol, Relationship } from "~/schema/api-docs";

/** Conformances beyond this many collapse behind a count (spec 05 §3.2). */
export const STRIP_COLLAPSE_AFTER = 5;

/** One row of a class page's relationship strip. */
export interface StripRow {
  label: "Conforms to" | "Metaclass" | "Instance class" | "Hierarchy";
  /** Doc ids rendered as references; a plain-text row has none. */
  ids: string[];
  /** Plain text for rows that are not references. */
  text?: string;
}

const outgoing = (symbol: ApiSymbol, relationships: readonly Relationship[], kind: Relationship["kind"]) =>
  relationships.filter((edge) => edge.kind === kind && edge.sourceEntityKey === symbol.identityKey);

/** Doc id of a Class's metaclass, as published by its typed relationship. */
export function metaclassId(symbol: ApiSymbol, relationships: readonly Relationship[] = symbol.relationships): string | undefined {
  return outgoing(symbol, relationships, "metaclassOf")[0]?.target;
}

/** Doc id of the Class represented by a metaclass, as published by the inverse relation. */
export function instanceClassId(symbol: ApiSymbol, relationships: readonly Relationship[] = symbol.relationships): string | undefined {
  return relationships.find((edge) => edge.kind === "metaclassOf" && edge.targetEntityKey === symbol.identityKey)?.source;
}

/** Directly related page ids derived from typed relationship endpoints. */
export function relatedIds(
  symbol: ApiSymbol,
  relationships: readonly Relationship[],
  kind: Relationship["kind"],
  direction: "outgoing" | "incoming",
): string[] {
  const identity = symbol.identityKey;
  const matches = relationships.filter((edge) => edge.kind === kind &&
    (direction === "outgoing" ? edge.sourceEntityKey === identity : edge.targetEntityKey === identity));
  return [...new Set(matches.map((edge) => direction === "outgoing" ? edge.target : edge.source))];
}

/**
 * The superclass chain from the root down to `symbol`, ending with `symbol` itself. A superclass
 * the bundle does not publish ends the walk but still appears, so the chain is never silently cut.
 * Every step follows a typed relationship; declaration shape and rendered strings are not consulted.
 */
export function ancestorChain(
  symbol: ApiSymbol,
  get: (id: string) => ApiSymbol | undefined,
  relationships: readonly Relationship[] = symbol.relationships,
): string[] {
  const chain = [symbol.id];
  const seen = new Set(chain);
  let current: ApiSymbol | undefined = symbol;
  while (current) {
    const parent = outgoing(current, relationships, "inherits")[0]?.target;
    if (!parent || seen.has(parent)) break;
    chain.unshift(parent);
    seen.add(parent);
    current = get(parent);
  }
  return chain;
}

/** The rows of the relationship strip; a row appears only when it has something to say. */
export function stripRows(
  symbol: ApiSymbol,
  get: (id: string) => ApiSymbol | undefined,
  relationships: readonly Relationship[] = symbol.relationships,
): StripRow[] {
  const rows: StripRow[] = [];
  const conformances = relatedIds(symbol, relationships, "conformsTo", "outgoing");
  if (conformances.length > 0) rows.push({ label: "Conforms to", ids: conformances });
  const metaclass = metaclassId(symbol, relationships);
  if (metaclass) rows.push({ label: "Metaclass", ids: [metaclass] });
  const instanceClass = symbol.kind === "metaclass" ? instanceClassId(symbol, relationships) : undefined;
  if (instanceClass) rows.push({ label: "Instance class", ids: [instanceClass] });
  const chain = ancestorChain(symbol, get, relationships);
  if (chain.length > 1) rows.push({ label: "Hierarchy", ids: chain });
  return rows;
}
