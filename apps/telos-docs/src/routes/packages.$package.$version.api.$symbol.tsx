import { createFileRoute, notFound } from "@tanstack/react-router";
import { SymbolPage, type SymbolPageLinks } from "~/components/docs/symbol-page";
import { moduleSlug, packageView } from "~/lib/bundle";

export const Route = createFileRoute("/packages/$package/$version/api/$symbol")({
  loader: ({ params }) => { const view = packageView(params.package, params.version); if (!view?.symbolsById.has(params.symbol)) throw notFound(); },
  head: ({ params }) => { const symbol = packageView(params.package, params.version)?.symbolsById.get(params.symbol); return { meta: [{ title: `${symbol?.name ?? "Not found"} — Telos API` }, { name: "description", content: symbol?.summary ?? "" }] }; },
  component: PackageSymbolRoute,
});

function PackageSymbolRoute() {
  const { package: name, version, symbol: id } = Route.useParams();
  const view = packageView(name, version)!;
  const links: SymbolPageLinks = {
    basePath: view.basePath,
    get: (target) => view.symbolsById.get(target),
    references: view.references,
    relationships: view.relationships,
    symbol: (target, className, children) => <a href={`${view.basePath}/api/${encodeURIComponent(target)}`} className={className}>{children}</a>,
    module: (path, className, children) => <a href={`${view.basePath}/modules/${encodeURIComponent(moduleSlug(path))}`} className={className}>{children}</a>,
  };
  return <SymbolPage symbol={view.symbolsById.get(id)!} links={links} />;
}
