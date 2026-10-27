import raw from "@bundle";
import { type ApiSymbol, type ApiModule, type Reference, type Relationship, type SearchDocument, parseDocumentationInput } from "~/schema/api-docs";
import { documentsFromSymbols } from "~/lib/search";

/** The validated bundle; a bad or mismatched schema fails the build here. */
const input = parseDocumentationInput(raw);

/** The package shown by legacy root routes. Package-scoped routes will select peers from `collection`. */
export const bundle = input.bundle;

/** All resolved packages when Archon supplied a collection input. */
export const collection = input.collection;

const ROOT = "~root";

export const moduleSlug = (path: readonly string[]) => (path.length === 0 ? ROOT : path.join("."));
export const moduleLabel = (path: readonly string[]) => (path.length === 0 ? "(root)" : path.join("."));

export interface PackageView {
  bundle: typeof bundle;
  /** Empty for the legacy single-package routes; otherwise the package/version URL prefix. */
  basePath: string;
  modules: ApiModule[];
  symbolsById: Map<string, ApiSymbol>;
  /** The reference index by doc id, for hover cards. */
  references: Map<string, Reference>;
  /** Typed relationship graph across the resolved collection. */
  relationships: Relationship[];
  searchEntries: SearchEntry[];
  /** Documents the search runs over: the bundle's own, or derived from its symbols for an older bundle. */
  searchDocuments: SearchDocument[];
}

function packageBase(name: string, version: string) {
  return `/packages/${encodeURIComponent(name)}/${encodeURIComponent(version)}`;
}

function makePackageView(packageBundle: typeof bundle, basePath = "", relationships: Relationship[] = packageBundle.relationships): PackageView {
  const symbolsById = new Map(packageBundle.symbols.map((symbol) => [symbol.id, symbol]));
  const known = new Map(packageBundle.modules.map((module) => [moduleSlug(module.path), module]));
  for (const symbol of packageBundle.symbols) {
    const slug = moduleSlug(symbol.module);
    if (!known.has(slug)) known.set(slug, { path: symbol.module, summary: "", body: "" });
  }
  const modules = [...known.values()].sort((a, b) => moduleLabel(a.path).localeCompare(moduleLabel(b.path)));
  const searchEntries = packageBundle.symbols.filter((symbol) => symbol.kind !== "metaclass").flatMap((symbol) => [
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
  const searchDocuments = packageBundle.searchDocuments.length > 0 ? packageBundle.searchDocuments : documentsFromSymbols(packageBundle.symbols);
  const references = new Map(packageBundle.referenceIndex.map((reference) => [reference.id, reference]));
  return { bundle: packageBundle, basePath, modules, symbolsById, references, relationships, searchEntries, searchDocuments };
}

const relationshipGraph = (collection?.packages ?? [bundle]).flatMap((packageBundle) => packageBundle.relationships)
  .sort((a, b) => a.kind.localeCompare(b.kind) || a.sourceEntityKey.localeCompare(b.sourceEntityKey) || a.targetEntityKey.localeCompare(b.targetEntityKey));

export const defaultView = makePackageView(bundle, "", relationshipGraph);

export const packageViews = (collection?.packages ?? []).map((packageBundle) =>
  makePackageView(packageBundle, packageBase(packageBundle.package.name, packageBundle.package.version), relationshipGraph),
);

/** Finds a package from a collection route, rejecting unknown package/version pairs. */
export function packageView(name: string, version: string): PackageView | undefined {
  return packageViews.find((view) => view.bundle.package.name === name && view.bundle.package.version === version);
}

/** Finds an API symbol by its canonical artifact identity across the package collection. */
export function apiSymbolForEntityKey(identityKey: string): { view: PackageView; symbol: ApiSymbol } | undefined {
  const views = packageViews.length > 0 ? packageViews : [defaultView];
  for (const view of views) {
    const symbol = view.bundle.symbols.find((candidate) => candidate.identityKey === identityKey);
    if (symbol) return { view, symbol };
  }
  return undefined;
}

/** Returns the package-qualified page route for an API symbol identity. */
export function apiHrefForEntityKey(identityKey: string, fallbackBasePath = ""): string | undefined {
  const views = packageViews.length > 0 ? packageViews : [defaultView];
  for (const view of views) {
    const module = view.modules.find((candidate) => candidate.identityKey === identityKey);
    if (module) return `${view.basePath || fallbackBasePath}/modules/${encodeURIComponent(moduleSlug(module.path))}`;
    for (const symbol of view.bundle.symbols) {
      const base = (view.basePath || fallbackBasePath) + "/api/" + encodeURIComponent(symbol.id);
      if (symbol.identityKey === identityKey) return base;
      const member = symbol.members.find((candidate) => candidate.identityKey === identityKey);
      if (member) return `${base}#${encodeURIComponent(member.anchor)}`;
    }
  }
  return undefined;
}

export function href(view: PackageView, suffix = "/"): string {
  return `${view.basePath}${suffix}`;
}

function symbolsIn(view: PackageView, path: readonly string[]): ApiSymbol[] {
  const slug = moduleSlug(path);
  return view.bundle.symbols.filter((symbol) => symbol.kind !== "metaclass" && moduleSlug(symbol.module) === slug).sort((a, b) => a.name.localeCompare(b.name));
}

function moduleIn(view: PackageView, slug: string): ApiModule | undefined {
  return view.modules.find((module) => moduleSlug(module.path) === slug);
}

/** Compatibility exports for the legacy single-package routes. */
export const symbolsById = defaultView.symbolsById;
export const references = defaultView.references;

export function symbolsOf(path: readonly string[]): ApiSymbol[];
export function symbolsOf(view: PackageView, path: readonly string[]): ApiSymbol[];
export function symbolsOf(viewOrPath: PackageView | readonly string[], path?: readonly string[]): ApiSymbol[] {
  return symbolsIn(path ? viewOrPath as PackageView : defaultView, path ?? viewOrPath as readonly string[]);
}

export function moduleBySlug(slug: string): ApiModule | undefined;
export function moduleBySlug(view: PackageView, slug: string): ApiModule | undefined;
export function moduleBySlug(viewOrSlug: PackageView | string, slug?: string): ApiModule | undefined {
  return moduleIn(slug ? viewOrSlug as PackageView : defaultView, slug ?? viewOrSlug as string);
}

/** Every module, including ones that only appear through their symbols. */
export const modules = defaultView.modules;

export interface SearchEntry {
  title: string;
  kind: string;
  to: string;
  hash?: string;
  detail: string;
  summary: string;
}

/** Client search index: one entry per symbol and per member, built from the bundle only. */
export const searchEntries = defaultView.searchEntries;
