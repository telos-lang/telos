import type { ApiSymbol, SearchDocument } from "~/schema/api-docs";

/** A parsed query: operators narrow the candidate set, the remaining words rank it. */
export interface ParsedQuery {
  /** Allowed document kinds from `kind:` / `type:`; empty means any. */
  kinds: string[];
  /** Module path prefixes from `module:`; a document matches any of them. */
  modules: string[];
  /** Free-text words, lower-cased. */
  terms: string[];
  /** Dotted words like `Iterator.Item`, matched against the end of a qualified name. */
  qualified: string[];
}

/** `type:` is the same operator as `kind:`; `data` also matches enums, which are data. */
const KIND_ALIASES: Record<string, string[]> = { data: ["data", "enum"], alias: ["alias", "typeAlias"], typealias: ["alias", "typeAlias"] };

/** Splits a query into operators, qualified lookups and words. An unknown `word:` stays a word. */
export function parseQuery(input: string): ParsedQuery {
  const parsed: ParsedQuery = { kinds: [], modules: [], terms: [], qualified: [] };
  for (const word of input.trim().split(/\s+/).filter(Boolean)) {
    const operator = /^(kind|type|module):(.*)$/i.exec(word);
    if (operator && operator[2]) {
      const value = operator[2];
      if (operator[1]!.toLowerCase() === "module") parsed.modules.push(value.toLowerCase());
      else parsed.kinds.push(...(KIND_ALIASES[value.toLowerCase()] ?? [value]));
    } else if (operator) {
      continue; // `kind:` with nothing after it narrows nothing yet
    } else if (/^[^.]+(\.[^.]+)+$/.test(word)) {
      parsed.qualified.push(word.toLowerCase());
    } else {
      parsed.terms.push(word.toLowerCase());
    }
  }
  return parsed;
}

const has = (text: string | undefined, needle: string) => (text ?? "").toLowerCase().includes(needle);

/** Higher is better; zero means the document does not match. */
function score(doc: SearchDocument, query: ParsedQuery): number {
  const name = doc.displayName.toLowerCase();
  const qualifiedName = doc.qualifiedName.toLowerCase();
  let total = 0;
  for (const term of query.terms) {
    let best = 0;
    if (name === term) best = 100;
    else if (name.startsWith(term)) best = 60;
    else if (doc.tokens.some((token) => token.toLowerCase() === term)) best = 45;
    else if (name.includes(term)) best = 30;
    else if (has(doc.qualifiedName, term)) best = 15;
    else if (has(doc.summary, term)) best = 5;
    if (best === 0) return 0;
    total += best;
  }
  for (const path of query.qualified) {
    if (qualifiedName !== path && !qualifiedName.endsWith(`.${path}`)) return 0;
    total += 120;
  }
  return total === 0 ? 1 : total; // operators alone list everything they allow
}

/** Runs a query over the documents; symbols outrank members of equal score. */
export function search(docs: readonly SearchDocument[], input: string, limit = 50): SearchDocument[] {
  const query = parseQuery(input);
  if (!input.trim()) return [];
  const kinds = new Set(query.kinds.map((kind) => kind.toLowerCase()));
  return docs
    .filter((doc) => kinds.size === 0 || kinds.has(doc.kind.toLowerCase()))
    .filter((doc) => query.modules.length === 0 || query.modules.some((prefix) => doc.module.join(".").toLowerCase().startsWith(prefix)))
    .map((doc) => ({ doc, matched: score(doc, query), value: score(doc, query) * 2 + (doc.memberOf ? 0 : 1) }))
    .filter((hit) => hit.matched > 0)
    .sort((a, b) => b.value - a.value || a.doc.qualifiedName.localeCompare(b.doc.qualifiedName))
    .slice(0, limit)
    .map((hit) => hit.doc);
}

/** Search documents for a bundle that predates `searchDocuments`, built from its symbols. */
export function documentsFromSymbols(symbols: readonly ApiSymbol[]): SearchDocument[] {
  return symbols.flatMap((symbol) => [
    {
      id: symbol.id,
      kind: symbol.kind,
      displayName: symbol.name,
      qualifiedName: symbol.id,
      module: symbol.module,
      ...(symbol.summary ? { summary: symbol.summary } : {}),
      tokens: [symbol.name, ...symbol.members.map((member) => member.name)],
    },
    ...symbol.members.map((member) => ({
      id: `${symbol.id}#${member.anchor}`,
      kind: member.kind,
      displayName: member.name,
      qualifiedName: `${symbol.id}.${member.name}`,
      module: symbol.module,
      memberOf: symbol.id,
      ...(member.summary ? { summary: member.summary } : {}),
      tokens: [member.name],
    })),
  ]);
}

/** Where a search hit goes: a symbol's page, or a member's anchor on its owner's page. */
export function hitPath(doc: SearchDocument): { symbol: string; hash?: string } {
  if (!doc.memberOf) return { symbol: doc.id };
  const hash = doc.id.slice(doc.memberOf.length + 1);
  return { symbol: doc.memberOf, hash };
}
