import type { ApiSymbol } from "~/schema/api-docs";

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

/**
 * The superclass chain from the root down to `symbol`, ending with `symbol` itself. A superclass
 * the bundle does not publish ends the walk but still appears, so the chain is never silently cut.
 */
export function ancestorChain(symbol: ApiSymbol, get: (id: string) => ApiSymbol | undefined): string[] {
  const chain = [symbol.id];
  const seen = new Set(chain);
  let next = symbol.superclass;
  while (next && !seen.has(next)) {
    chain.unshift(next);
    seen.add(next);
    next = get(next)?.superclass;
  }
  return chain;
}

/** The rows of the relationship strip; a row appears only when it has something to say. */
export function stripRows(symbol: ApiSymbol, get: (id: string) => ApiSymbol | undefined): StripRow[] {
  const rows: StripRow[] = [];
  if (symbol.conformances.length > 0) rows.push({ label: "Conforms to", ids: [...symbol.conformances] });
  if (symbol.metaclass) rows.push({ label: "Metaclass", ids: [symbol.metaclass] });
  // A metaclass page names the class it is the class object of; its id is the class's plus `:class`.
  if (symbol.kind === "metaclass") rows.push({ label: "Instance class", ids: [symbol.id.replace(/:class$/, "")] });
  const chain = ancestorChain(symbol, get);
  if (chain.length > 1) rows.push({ label: "Hierarchy", ids: chain });
  return rows;
}
