import raw from "@bundle";
import { type ApiSymbol, type ApiModule, parseDocumentationInput } from "~/schema/api-docs";

/** The validated bundle; a bad or mismatched schema fails the build here. */
const input = parseDocumentationInput(raw);

/** The package shown by legacy root routes. Package-scoped routes will select peers from `collection`. */
export const bundle = input.bundle;

/** All resolved packages when Archon supplied a collection input. */
export const collection = input.collection;

const ROOT = "~root";

export const moduleSlug = (path: readonly string[]) => (path.length === 0 ? ROOT : path.join("."));
export const moduleLabel = (path: readonly string[]) => (path.length === 0 ? "(root)" : path.join("."));

export const symbolsById = new Map(bundle.symbols.map((symbol) => [symbol.id, symbol]));

export function symbolsOf(path: readonly string[]): ApiSymbol[] {
  const slug = moduleSlug(path);
  return bundle.symbols.filter((symbol) => moduleSlug(symbol.module) === slug).sort((a, b) => a.name.localeCompare(b.name));
}

export function moduleBySlug(slug: string): ApiModule | undefined {
  return modules.find((module) => moduleSlug(module.path) === slug);
}

/** Every module, including ones that only appear through their symbols. */
export const modules: ApiModule[] = (() => {
  const known = new Map(bundle.modules.map((module) => [moduleSlug(module.path), module]));
  for (const symbol of bundle.symbols) {
    const slug = moduleSlug(symbol.module);
    if (!known.has(slug)) known.set(slug, { path: symbol.module, summary: "", body: "" });
  }
  return [...known.values()].sort((a, b) => moduleLabel(a.path).localeCompare(moduleLabel(b.path)));
})();

export interface SearchEntry {
  title: string;
  kind: string;
  to: string;
  hash?: string;
  detail: string;
  summary: string;
}

/** Client search index: one entry per symbol and per member, built from the bundle only. */
export const searchEntries: SearchEntry[] = bundle.symbols.flatMap((symbol) => [
  { title: symbol.name, kind: symbol.kind, to: symbol.id, detail: `${moduleLabel(symbol.module)}.${symbol.name}`, summary: symbol.summary },
  ...symbol.members.map((member) => ({
    title: member.name,
    kind: member.kind,
    to: symbol.id,
    hash: member.anchor,
    detail: `${symbol.name}#${member.name}`,
    summary: member.summary,
  })),
]);
