import { useRouterState } from "@tanstack/react-router";
import { useEffect, useMemo, useState, type KeyboardEvent } from "react";
import { moduleSlug } from "~/lib/bundle";
import { branchKeys, buildTree, filterTree, visibleRows } from "~/lib/module-tree";
import { cn } from "~/lib/utils";
import { usePackageView } from "./package-context";

/** Most rows rendered at once (the Universe tree is 421 rows fully open, so this never clips it); a filter that matches more asks to be narrowed instead of rendering them all. */
const MAX_ROWS = 500;

const glyph: Record<string, { letter: string; className: string }> = {
  class: { letter: "C", className: "text-api-class" },
  trait: { letter: "T", className: "text-api-trait" },
  data: { letter: "D", className: "text-api-data" },
  enum: { letter: "E", className: "text-api-data" },
  alias: { letter: "A", className: "text-api-type" },
  typeAlias: { letter: "A", className: "text-api-type" },
};

/** A one-letter kind mark: small, not a badge, and named for assistive technology. */
function KindIcon({ kind }: { kind: string }) {
  const { letter, className } = glyph[kind] ?? { letter: "·", className: "text-api-static" };
  return (
    <span title={kind} className={cn("inline-flex size-4 shrink-0 items-center justify-center rounded-sm border text-[10px] font-semibold leading-none", className)}>
      <span aria-hidden="true">{letter}</span>
      <span className="sr-only">{kind}</span>
    </span>
  );
}

/** The module and symbol the current URL points at, if it points at one. */
function useActive(basePath: string, symbolModule: (id: string) => string[] | undefined, moduleBySlug: (slug: string) => string[] | undefined) {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  return useMemo(() => {
    const rest = pathname.startsWith(basePath) ? pathname.slice(basePath.length) : pathname;
    const api = /^\/api\/([^/]+)/.exec(rest);
    if (api?.[1]) {
      const id = decodeURIComponent(api[1]);
      return { symbolId: id, module: symbolModule(id) };
    }
    const mod = /^\/modules\/([^/]+)/.exec(rest);
    if (mod?.[1]) return { symbolId: undefined, module: moduleBySlug(decodeURIComponent(mod[1])) };
    return { symbolId: undefined, module: undefined };
  }, [pathname, basePath, symbolModule, moduleBySlug]);
}

/** Package navigation: overview, module index, and a collapsible module tree with a filter. */
export function ModuleTree({ onNavigate }: { onNavigate?: () => void }) {
  const view = usePackageView();
  const tree = useMemo(() => buildTree(view.modules, view.bundle.symbols), [view]);
  const active = useActive(
    view.basePath,
    (id) => view.symbolsById.get(id)?.module,
    (slug) => view.modules.find((module) => moduleSlug(module.path) === slug)?.path,
  );
  const [query, setQuery] = useState("");
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set(branchKeys(active.module ?? [])));
  // Navigating (or following a search hit) opens the branch of the page now shown.
  useEffect(() => {
    if (active.module) setExpanded((open) => new Set([...open, ...branchKeys(active.module!)]));
  }, [active.module]);

  const filtering = query.trim() !== "";
  const shown = useMemo(() => filterTree(tree, query, active.module ?? []), [tree, query, active.module]);
  // A filter opens every branch it kept, so its matches are visible without clicking.
  const open = useMemo(() => {
    if (!filtering) return expanded;
    const all = new Set<string>();
    const walk = (nodes: typeof shown) => nodes.forEach((node) => (all.add(node.key), walk(node.children)));
    walk(shown);
    return all;
  }, [filtering, expanded, shown]);
  const rows = useMemo(() => visibleRows(shown, open), [shown, open]);
  const clipped = rows.length > MAX_ROWS;

  const toggle = (key: string) =>
    setExpanded((current) => {
      const next = new Set(current);
      if (!next.delete(key)) next.add(key);
      return next;
    });

  const onKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    const items = [...event.currentTarget.querySelectorAll<HTMLElement>("[data-tree-row]")];
    const index = items.indexOf(document.activeElement as HTMLElement);
    const move = (to: number) => items[Math.max(0, Math.min(items.length - 1, to))]?.focus();
    const current = items[index];
    switch (event.key) {
      case "ArrowDown":
        event.preventDefault();
        move(index + 1);
        break;
      case "ArrowUp":
        event.preventDefault();
        move(index - 1);
        break;
      case "ArrowRight":
        if (current?.dataset.branch && !open.has(current.dataset.branch)) (event.preventDefault(), toggle(current.dataset.branch));
        else move(index + 1);
        break;
      case "ArrowLeft":
        if (current?.dataset.branch && open.has(current.dataset.branch) && !filtering) (event.preventDefault(), toggle(current.dataset.branch));
        break;
    }
  };

  const link = "block rounded-md px-2 py-1 text-sm text-muted-foreground hover:bg-accent hover:text-accent-foreground";
  return (
    <nav aria-label="Package" className="space-y-3 p-3" onClick={(event) => (event.target as HTMLElement).closest("a") && onNavigate?.()}>
      <div>
        <a href={`${view.basePath}/`} className={link}>Overview</a>
        <a href={`${view.basePath}/modules/`} className={link}>Modules</a>
      </div>
      <input
        type="search"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder="Filter modules and symbols"
        aria-label="Filter modules and symbols"
        className="w-full rounded-md border bg-background px-2 py-1 text-sm"
      />
      <ul role="tree" aria-label="Modules" onKeyDown={onKeyDown} className="space-y-px">
        {rows.slice(0, MAX_ROWS).map((row) => {
          const style = { paddingLeft: `${row.depth * 0.75 + 0.5}rem` };
          if (row.kind === "module") {
            const isOpen = open.has(row.node.key);
            const hasContent = row.node.children.length > 0 || row.node.symbols.length > 0;
            return (
              <li key={row.key} role="treeitem" aria-expanded={hasContent ? isOpen : undefined} aria-selected={row.node.key === (active.module ?? []).join(".") && !active.symbolId}>
                <div className="flex items-center" style={style}>
                  {hasContent ? (
                    <button
                      type="button"
                      data-tree-row
                      data-branch={row.node.key}
                      aria-label={`${isOpen ? "Collapse" : "Expand"} ${row.node.name}`}
                      onClick={() => toggle(row.node.key)}
                      className="mr-1 inline-flex size-4 items-center justify-center rounded-sm text-muted-foreground hover:bg-accent"
                    >
                      <span aria-hidden="true">{isOpen ? "▾" : "▸"}</span>
                    </button>
                  ) : (
                    <span className="mr-1 inline-block size-4" />
                  )}
                  {row.node.real ? (
                    <a href={`${view.basePath}/modules/${encodeURIComponent(moduleSlug(row.node.path))}`} className="min-w-0 flex-1 truncate py-1 text-sm font-medium text-foreground hover:underline">
                      {row.node.name}
                    </a>
                  ) : (
                    <span className="min-w-0 flex-1 truncate py-1 text-sm font-medium text-foreground">{row.node.name}</span>
                  )}
                </div>
              </li>
            );
          }
          const symbol = row.symbol!;
          const selected = symbol.id === active.symbolId;
          return (
            <li key={row.key} role="treeitem" aria-selected={selected}>
              <a
                data-tree-row
                href={`${view.basePath}/api/${encodeURIComponent(symbol.id)}`}
                aria-current={selected ? "page" : undefined}
                style={style}
                className={cn(link, "flex items-center gap-2", selected && "bg-accent font-medium text-accent-foreground")}
              >
                <KindIcon kind={symbol.kind} />
                <span className="truncate">{symbol.name}</span>
              </a>
            </li>
          );
        })}
      </ul>
      {clipped && <p className="px-2 text-xs text-muted-foreground">Showing the first {MAX_ROWS} of {rows.length} entries; narrow the filter to see the rest.</p>}
      {filtering && rows.length === 0 && <p className="px-2 text-xs text-muted-foreground">Nothing matches.</p>}
    </nav>
  );
}
