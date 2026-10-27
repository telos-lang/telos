import { Link, createFileRoute, notFound } from "@tanstack/react-router";
import { SymbolPage, type SymbolPageLinks } from "~/components/docs/symbol-page";
import { defaultView, moduleSlug, references, symbolsById } from "~/lib/bundle";

const links: SymbolPageLinks = {
  basePath: null,
  get: (id) => symbolsById.get(id),
  references,
  relationships: defaultView.relationships,
  symbol: (id, className, children) => (
    <Link to="/api/$symbol" params={{ symbol: id }} className={className}>
      {children}
    </Link>
  ),
  module: (path, className, children) => (
    <Link to="/modules/$module" params={{ module: moduleSlug(path) }} className={className}>
      {children}
    </Link>
  ),
};

export const Route = createFileRoute("/api/$symbol")({
  loader: ({ params }) => {
    if (!symbolsById.has(params.symbol)) throw notFound();
  },
  head: ({ params }) => {
    const symbol = symbolsById.get(params.symbol);
    return { meta: [{ title: `${symbol?.name ?? "Not found"} — Telos API` }, { name: "description", content: symbol?.summary ?? "" }] };
  },
  component: DefaultSymbolRoute,
});

function DefaultSymbolRoute() {
  const { symbol } = Route.useParams();
  return <SymbolPage symbol={symbolsById.get(symbol)!} links={links} />;
}
