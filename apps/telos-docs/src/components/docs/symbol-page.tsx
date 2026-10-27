import type { ReactNode } from "react";
import { ApiBasePathContext, ApiSignature } from "~/components/docs/api-signature";
import { DocumentationBody } from "~/components/docs/documentation-body";
import { MemberList, memberSections } from "~/components/docs/member-list";
import { PageToc, type TocItem } from "~/components/docs/page-toc";
import { SymbolKind } from "~/components/docs/symbol-kind";
import { Badge } from "~/components/ui/badge";
import type { ApiSymbol } from "~/schema/api-docs";
import { moduleLabel } from "~/lib/bundle";

/**
 * How a route reaches other pages. The default-package routes link with the router's client-side
 * `Link`; package routes link with plain anchors under their base path. The page body is the same.
 */
export interface SymbolPageLinks {
  /** Base path for signature links, or null when signatures render unlinked. */
  basePath: string | null;
  /** Whether the bundle publishes a page for `id`. */
  has: (id: string) => boolean;
  /** A link to the page of the symbol `id`. */
  symbol: (id: string, className: string, children: ReactNode) => ReactNode;
  /** A link to the page of a module. */
  module: (path: readonly string[], className: string, children: ReactNode) => ReactNode;
}

const linkClass = "font-mono text-primary hover:underline";

function IdList({ label, ids, links }: { label: string; ids: readonly string[]; links: SymbolPageLinks }) {
  if (ids.length === 0) return null;
  return (
    <div className="mt-1 text-sm text-muted-foreground">
      {label}:{" "}
      {ids.map((id, index) => (
        <span key={id}>
          {index > 0 && ", "}
          {links.has(id) ? links.symbol(id, linkClass, id) : <span className="font-mono text-foreground">{id}</span>}
        </span>
      ))}
    </div>
  );
}

/** The declaration page of one symbol, shared by the default-package and package routes. */
export function SymbolPage({ symbol, links }: { symbol: ApiSymbol; links: SymbolPageLinks }) {
  const groups = memberSections(symbol.members);
  const toc: TocItem[] = [
    { id: "overview", label: "Overview" },
    ...groups.map((group) => ({ id: group.id, label: group.title })),
    ...(symbol.examples.length ? [{ id: "examples", label: "Examples" }] : []),
    ...(symbol.seeAlso.length ? [{ id: "see-also", label: "See also" }] : []),
  ];
  return (
    <ApiBasePathContext.Provider value={links.basePath}>
      <div className="flex gap-10">
        <article className="min-w-0 flex-1">
          <nav aria-label="Breadcrumb" className="text-sm text-muted-foreground">
            {links.module(symbol.module, "font-mono hover:text-foreground", moduleLabel(symbol.module))} / <span className="font-mono text-foreground">{symbol.name}</span>
          </nav>
          <div className="mt-4 flex items-center gap-2">
            <SymbolKind kind={symbol.kind} />
            {symbol.deprecated && <Badge variant="warning">deprecated</Badge>}
          </div>
          <h1 className="mt-2 font-mono text-3xl font-semibold tracking-tight">{symbol.name}</h1>
          <IdList label="Extends" ids={symbol.superclass ? [symbol.superclass] : []} links={links} />
          <IdList label="Conforms to" ids={symbol.conformances ?? []} links={links} />
          <IdList label="Subclasses" ids={symbol.subclasses} links={links} />
          <IdList label="Implemented by" ids={symbol.implementedBy} links={links} />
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
                    {ref.target && links.has(ref.target) ? links.symbol(ref.target, linkClass, ref.label)
                      : ref.url && /^https?:\/\//.test(ref.url) ? <a href={ref.url} rel="noopener noreferrer" className="text-primary hover:underline">{ref.label}</a>
                      : <span>{ref.label}</span>}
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
