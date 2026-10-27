import type { ApiModule, ApiSymbol } from "~/schema/api-docs";

/** A module in the sidebar tree: one path segment, its symbols, and its child modules. */
export interface TreeNode {
  /** Dotted module path; the root module's key is the empty string. */
  key: string;
  /** The last path segment, or `(root)`. */
  name: string;
  path: string[];
  symbols: { id: string; name: string; kind: ApiSymbol["kind"] }[];
  children: TreeNode[];
  /** Whether a module record or symbols exist at this exact path (not only descendants). */
  real: boolean;
}

const keyOf = (path: readonly string[]) => path.join(".");

/** Builds the module hierarchy. Intermediate paths that hold nothing themselves become empty branches. */
export function buildTree(modules: readonly ApiModule[], symbols: readonly ApiSymbol[]): TreeNode[] {
  const nodes = new Map<string, TreeNode>();
  const roots: TreeNode[] = [];
  const ensure = (path: readonly string[], real: boolean): TreeNode => {
    const key = keyOf(path);
    let node = nodes.get(key);
    if (!node) {
      node = { key, name: path.length === 0 ? "(root)" : path[path.length - 1]!, path: [...path], symbols: [], children: [], real };
      nodes.set(key, node);
      if (path.length <= 1) roots.push(node);
      else ensure(path.slice(0, -1), false).children.push(node);
    } else if (real) node.real = true;
    return node;
  };
  for (const module of modules) ensure(module.path, true);
  for (const symbol of symbols.filter((candidate) => candidate.kind !== "metaclass")) ensure(symbol.module, true).symbols.push({ id: symbol.id, name: symbol.name, kind: symbol.kind });
  const sort = (list: TreeNode[]) => {
    list.sort((a, b) => a.name.localeCompare(b.name));
    for (const node of list) {
      node.symbols.sort((a, b) => a.name.localeCompare(b.name));
      sort(node.children);
    }
  };
  sort(roots);
  return roots;
}

/** Keys of every branch that must be open for the module at `path` to be visible. */
export function branchKeys(path: readonly string[]): string[] {
  return path.map((_, index) => keyOf(path.slice(0, index + 1)));
}

/**
 * Narrows the tree to nodes whose module or symbol names contain `query` (case-insensitive),
 * keeping their ancestors, and always keeping the branch of `active`. An empty query keeps everything.
 */
export function filterTree(tree: readonly TreeNode[], query: string, active: readonly string[] = []): TreeNode[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return [...tree];
  const keep = new Set(branchKeys(active));
  const visit = (node: TreeNode): TreeNode | undefined => {
    const children = node.children.map(visit).filter((child): child is TreeNode => child !== undefined);
    const selfMatch = node.name.toLowerCase().includes(needle);
    const symbols = selfMatch ? node.symbols : node.symbols.filter((symbol) => symbol.name.toLowerCase().includes(needle));
    if (selfMatch || symbols.length > 0 || children.length > 0 || keep.has(node.key)) return { ...node, symbols, children };
    return undefined;
  };
  return tree.map(visit).filter((node): node is TreeNode => node !== undefined);
}

/** One visible row, for keyboard movement and for bounding what is rendered. */
export interface TreeRow {
  kind: "module" | "symbol";
  key: string;
  depth: number;
  node: TreeNode;
  symbol?: TreeNode["symbols"][number];
}

/** The rows currently visible: a branch's contents appear only when its key is expanded. */
export function visibleRows(tree: readonly TreeNode[], expanded: ReadonlySet<string>): TreeRow[] {
  const rows: TreeRow[] = [];
  const walk = (nodes: readonly TreeNode[], depth: number) => {
    for (const node of nodes) {
      rows.push({ kind: "module", key: `m:${node.key}`, depth, node });
      if (!expanded.has(node.key)) continue;
      walk(node.children, depth + 1);
      for (const symbol of node.symbols) rows.push({ kind: "symbol", key: `s:${symbol.id}`, depth: depth + 1, node, symbol });
    }
  };
  walk(tree, 0);
  return rows;
}
