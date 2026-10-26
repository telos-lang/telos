import { createFileRoute, notFound } from "@tanstack/react-router";
import { ApiBasePathContext, ApiSignature } from "~/components/docs/api-signature";
import { DocumentationBody } from "~/components/docs/documentation-body";
import { MemberList, memberSections } from "~/components/docs/member-list";
import { PageToc, type TocItem } from "~/components/docs/page-toc";
import { SymbolKind } from "~/components/docs/symbol-kind";
import { Badge } from "~/components/ui/badge";
import { moduleLabel, moduleSlug, packageView } from "~/lib/bundle";

export const Route = createFileRoute("/packages/$package/$version/api/$symbol")({
  loader: ({ params }) => { const view = packageView(params.package, params.version); if (!view?.symbolsById.has(params.symbol)) throw notFound(); },
  head: ({ params }) => { const symbol = packageView(params.package, params.version)?.symbolsById.get(params.symbol); return { meta: [{ title: `${symbol?.name ?? "Not found"} — Telos API` }, { name: "description", content: symbol?.summary ?? "" }] }; },
  component: SymbolPage,
});

function SymbolPage() {
  const { package: name, version, symbol: id } = Route.useParams();
  const view = packageView(name, version)!;
  const symbol = view.symbolsById.get(id)!;
  const groups = memberSections(symbol.members);
  const toc: TocItem[] = [{ id: "overview", label: "Overview" }, ...groups.map((group) => ({ id: group.id, label: group.title })), ...(symbol.examples.length ? [{ id: "examples", label: "Examples" }] : []), ...(symbol.seeAlso.length ? [{ id: "see-also", label: "See also" }] : [])];
  return (
    <ApiBasePathContext.Provider value={view.basePath}>
      <div className="flex gap-10">
        <article className="min-w-0 flex-1">
          <nav aria-label="Breadcrumb" className="text-sm text-muted-foreground">
            <a href={`${view.basePath}/modules/${encodeURIComponent(moduleSlug(symbol.module))}`} className="font-mono hover:text-foreground">{moduleLabel(symbol.module)}</a> / <span className="font-mono text-foreground">{symbol.name}</span>
          </nav>
          <div className="mt-4 flex items-center gap-2">
            <SymbolKind kind={symbol.kind} />
            {symbol.deprecated && <Badge variant="warning">deprecated</Badge>}
          </div>
          <h1 className="mt-2 font-mono text-3xl font-semibold tracking-tight">{symbol.name}</h1>
          {symbol.superclass && (
            <div className="mt-1 text-sm text-muted-foreground">
              Extends:{" "}
              {view.symbolsById.has(symbol.superclass) ? (
                <a href={`${view.basePath}/api/${encodeURIComponent(symbol.superclass)}`} className="font-mono text-primary hover:underline">
                  {symbol.superclass}
                </a>
              ) : (
                <span className="font-mono text-foreground">{symbol.superclass}</span>
              )}
            </div>
          )}
          {symbol.conformances && symbol.conformances.length > 0 && (
            <div className="mt-1 text-sm text-muted-foreground">
              Conforms to:{" "}
              {symbol.conformances.map((c, i) => (
                <span key={c}>
                  {i > 0 && ", "}
                  {view.symbolsById.has(c) ? (
                    <a href={`${view.basePath}/api/${encodeURIComponent(c)}`} className="font-mono text-primary hover:underline">
                      {c}
                    </a>
                  ) : (
                    <span className="font-mono text-foreground">{c}</span>
                  )}
                </span>
              ))}
            </div>
          )}
          {symbol.subclasses.length > 0 && (
            <div className="mt-1 text-sm text-muted-foreground">
              Subclasses:{" "}
              {symbol.subclasses.map((c, i) => (
                <span key={c}>
                  {i > 0 && ", "}
                  {view.symbolsById.has(c) ? (
                    <a href={`${view.basePath}/api/${encodeURIComponent(c)}`} className="font-mono text-primary hover:underline">
                      {c}
                    </a>
                  ) : (
                    <span className="font-mono text-foreground">{c}</span>
                  )}
                </span>
              ))}
            </div>
          )}
          {symbol.implementedBy.length > 0 && (
            <div className="mt-1 text-sm text-muted-foreground">
              Implemented by:{" "}
              {symbol.implementedBy.map((c, i) => (
                <span key={c}>
                  {i > 0 && ", "}
                  {view.symbolsById.has(c) ? (
                    <a href={`${view.basePath}/api/${encodeURIComponent(c)}`} className="font-mono text-primary hover:underline">
                      {c}
                    </a>
                  ) : (
                    <span className="font-mono text-foreground">{c}</span>
                  )}
                </span>
              ))}
            </div>
          )}
          <div className="mt-3 rounded-lg border bg-muted/50 px-4 py-3"><ApiSignature signature={symbol.signature} /></div>
          <section id="overview" className="mt-5">
            {symbol.deprecated && <p className="mb-3 text-sm text-amber-700 dark:text-amber-300">Deprecated: {symbol.deprecated}</p>}
            {symbol.summary ? <p className="text-base">{symbol.summary}</p> : <p className="italic text-muted-foreground">Undocumented.</p>}
            <div className="mt-3"><DocumentationBody>{symbol.body}</DocumentationBody></div>
            {symbol.source && <p className="mt-3 font-mono text-xs text-muted-foreground">{symbol.source.path}:{symbol.source.line}</p>}
          </section>
          {groups.map((group) => <MemberList key={group.id} id={group.id} title={group.title} members={group.members} />)}
          {symbol.examples.length > 0 && (
            <section id="examples" className="mt-10">
              <h2 className="mb-3 border-b pb-2 text-xl font-semibold tracking-tight">Examples</h2>
              {symbol.examples.map((example, index) => (
                <figure key={index} className="mb-4">
                  {example.title && <figcaption className="mb-1 text-sm font-medium">{example.title}</figcaption>}
                  <pre className="overflow-x-auto rounded-lg border bg-muted/50 p-4 font-mono text-[13px] leading-6"><code>{example.code}</code></pre>
                </figure>
              ))}
            </section>
          )}
          {symbol.seeAlso.length > 0 && (
            <section id="see-also" className="mt-10">
              <h2 className="mb-3 border-b pb-2 text-xl font-semibold tracking-tight">See also</h2>
              <ul className="space-y-1 text-sm">
                {symbol.seeAlso.map((ref, index) => (
                  <li key={index}>
                    {ref.target && view.symbolsById.has(ref.target) ? (
                      <a href={`${view.basePath}/api/${encodeURIComponent(ref.target)}`} className="font-mono text-primary hover:underline">{ref.label}</a>
                    ) : ref.url && /^https?:\/\//.test(ref.url) ? (
                      <a href={ref.url} rel="noopener noreferrer" className="text-primary hover:underline">{ref.label}</a>
                    ) : (
                      <span>{ref.label}</span>
                    )}
                  </li>
                ))}
              </ul>
            </section>
          )}
        </article>
        <PageToc items={toc} />
      </div>
    </ApiBasePathContext.Provider>
  );
}
