import { createFileRoute, notFound } from "@tanstack/react-router";
import { DocumentationBody } from "~/components/docs/documentation-body";
import { SymbolKind } from "~/components/docs/symbol-kind";
import { moduleBySlug, moduleLabel, packageView, symbolsOf } from "~/lib/bundle";

export const Route = createFileRoute("/packages/$package/$version/modules/$module")({
  loader: ({ params }) => { const view = packageView(params.package, params.version); if (!view || !moduleBySlug(view, params.module)) throw notFound(); },
  component: ModulePage,
});

function ModulePage() {
  const { package: name, version, module: slug } = Route.useParams();
  const view = packageView(name, version)!;
  const module = moduleBySlug(view, slug)!;
  return <article><nav aria-label="Breadcrumb" className="text-sm text-muted-foreground"><a href={`${view.basePath}/`} className="hover:text-foreground">Overview</a> / <a href={`${view.basePath}/modules/`} className="hover:text-foreground">Modules</a></nav><p className="mt-4 text-xs font-semibold uppercase tracking-wide text-muted-foreground">Module</p><h1 className="font-mono text-3xl font-semibold tracking-tight">{moduleLabel(module.path)}</h1>{module.summary && <p className="mt-2 text-base text-muted-foreground">{module.summary}</p>}<div className="mt-4"><DocumentationBody>{module.body}</DocumentationBody></div><h2 className="mt-10 border-b pb-2 text-xl font-semibold tracking-tight">Symbols</h2><ul className="divide-y">{symbolsOf(view, module.path).map((symbol) => <li key={symbol.id} className="flex items-start gap-3 py-3"><SymbolKind kind={symbol.kind} className="mt-0.5" /><div><a href={`${view.basePath}/api/${encodeURIComponent(symbol.id)}`} className="font-mono text-sm font-medium text-primary hover:underline">{symbol.name}</a>{symbol.summary && <p className="text-sm text-muted-foreground">{symbol.summary}</p>}</div></li>)}</ul></article>;
}
