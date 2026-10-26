import { Link, createFileRoute, notFound } from "@tanstack/react-router";
import { DocumentationBody } from "~/components/docs/documentation-body";
import { SymbolKind } from "~/components/docs/symbol-kind";
import { moduleBySlug, moduleLabel, symbolsOf } from "~/lib/bundle";

export const Route = createFileRoute("/modules/$module")({
  loader: ({ params }) => {
    if (!moduleBySlug(params.module)) throw notFound();
  },
  component: ModulePage,
});

function ModulePage() {
  const { module: slug } = Route.useParams();
  const module = moduleBySlug(slug)!;
  const symbols = symbolsOf(module.path);
  return (
    <article>
      <nav aria-label="Breadcrumb" className="text-sm text-muted-foreground">
        <Link to="/" className="hover:text-foreground">Overview</Link> / <Link to="/modules" className="hover:text-foreground">Modules</Link>
      </nav>
      <p className="mt-4 text-xs font-semibold uppercase tracking-wide text-muted-foreground">Module</p>
      <h1 className="font-mono text-3xl font-semibold tracking-tight">{moduleLabel(module.path)}</h1>
      {module.summary && <p className="mt-2 text-base text-muted-foreground">{module.summary}</p>}
      <div className="mt-4"><DocumentationBody>{module.body}</DocumentationBody></div>
      <h2 className="mt-10 border-b pb-2 text-xl font-semibold tracking-tight">Symbols</h2>
      <ul className="divide-y">
        {symbols.map((symbol) => (
          <li key={symbol.id} className="flex items-start gap-3 py-3">
            <SymbolKind kind={symbol.kind} className="mt-0.5" />
            <div>
              <Link to="/api/$symbol" params={{ symbol: symbol.id }} className="font-mono text-sm font-medium text-primary hover:underline">{symbol.name}</Link>
              {symbol.summary && <p className="text-sm text-muted-foreground">{symbol.summary}</p>}
            </div>
          </li>
        ))}
      </ul>
    </article>
  );
}
