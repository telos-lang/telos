import { moduleLabel, moduleSlug, symbolsOf } from "~/lib/bundle";
import { usePackageView } from "./package-context";
import { SymbolKind } from "./symbol-kind";

/** Package navigation: overview, module index, and each module with its symbols. */
export function ModuleTree({ onNavigate }: { onNavigate?: () => void }) {
  const view = usePackageView();
  const link = "block rounded-md px-2 py-1 text-sm text-muted-foreground hover:bg-accent hover:text-accent-foreground";
  return (
    <nav aria-label="Package" className="space-y-4 p-3" onClick={(event) => (event.target as HTMLElement).closest("a") && onNavigate?.()}>
      <div>
        <a href={`${view.basePath}/`} className={link}>Overview</a>
        <a href={`${view.basePath}/modules/`} className={link}>Modules</a>
      </div>
      {view.modules.map((module) => (
        <div key={moduleSlug(module.path)}>
          <a href={`${view.basePath}/modules/${encodeURIComponent(moduleSlug(module.path))}`} className="block px-2 py-1 text-xs font-semibold uppercase tracking-wide text-foreground">
            {moduleLabel(module.path)}
          </a>
          <ul>
            {symbolsOf(view, module.path).map((symbol) => (
              <li key={symbol.id}>
                <a href={`${view.basePath}/api/${encodeURIComponent(symbol.id)}`} className={`${link} flex items-center justify-between gap-2`}>
                  <span className="truncate">{symbol.name}</span>
                  <SymbolKind kind={symbol.kind} className="shrink-0 scale-90" />
                </a>
              </li>
            ))}
          </ul>
        </div>
      ))}
    </nav>
  );
}
