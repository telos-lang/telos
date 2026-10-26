import { Link } from "@tanstack/react-router";
import { modules, moduleLabel, moduleSlug, symbolsOf } from "~/lib/bundle";
import { SymbolKind } from "./symbol-kind";

/** Package navigation: overview, module index, and each module with its symbols. */
export function ModuleTree({ onNavigate }: { onNavigate?: () => void }) {
  const link = "block rounded-md px-2 py-1 text-sm text-muted-foreground hover:bg-accent hover:text-accent-foreground";
  const active = { className: "bg-accent font-medium text-accent-foreground" };
  return (
    <nav aria-label="Package" className="space-y-4 p-3" onClick={(event) => (event.target as HTMLElement).closest("a") && onNavigate?.()}>
      <div>
        <Link to="/" className={link} activeOptions={{ exact: true }} activeProps={active}>Overview</Link>
        <Link to="/modules" className={link} activeOptions={{ exact: true }} activeProps={active}>Modules</Link>
      </div>
      {modules.map((module) => (
        <div key={moduleSlug(module.path)}>
          <Link to="/modules/$module" params={{ module: moduleSlug(module.path) }} className="block px-2 py-1 text-xs font-semibold uppercase tracking-wide text-foreground" activeProps={{ className: "text-primary" }}>
            {moduleLabel(module.path)}
          </Link>
          <ul>
            {symbolsOf(module.path).map((symbol) => (
              <li key={symbol.id}>
                <Link to="/api/$symbol" params={{ symbol: symbol.id }} className={`${link} flex items-center justify-between gap-2`} activeProps={active}>
                  <span className="truncate">{symbol.name}</span>
                  <SymbolKind kind={symbol.kind} className="shrink-0 scale-90" />
                </Link>
              </li>
            ))}
          </ul>
        </div>
      ))}
    </nav>
  );
}
