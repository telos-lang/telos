import type { ReactNode } from "react";
import { ApiBasePathContext, SemanticSignature, ReferencesContext } from "~/components/docs/semantic/semantic-signature";
import { DocumentationBody } from "~/components/docs/documentation-body";
import { DocumentationDirectives } from "~/components/docs/documentation-directives";
import { MemberList } from "~/components/docs/member-list";
import { PageToc } from "~/components/docs/page-toc";
import { SymbolKind } from "~/components/docs/symbol-kind";
import { Badge } from "~/components/ui/badge";
import type { ApiSymbol, Reference } from "~/schema/api-docs";
import { moduleLabel } from "~/lib/bundle";
import { STRIP_COLLAPSE_AFTER, ancestorChain, stripRows } from "~/lib/relationships";
import { hasHierarchy, memberSections, tocEntries } from "~/lib/sections";

/**
 * How a route reaches other pages. The default-package routes link with the router's client-side
 * `Link`; package routes link with plain anchors under their base path. The page body is the same.
 */
export interface SymbolPageLinks {
  /** Base path for signature links, or null when signatures render unlinked. */
  basePath: string | null;
  /** The symbol the bundle publishes for `id`, if any. */
  get: (id: string) => ApiSymbol | undefined;
  /** The reference index by doc id; hover cards read it. */
  references: ReadonlyMap<string, Reference>;
  /** A link to the page of the symbol `id`. */
  symbol: (id: string, className: string, children: ReactNode) => ReactNode;
  /** A link to the page of a module. */
  module: (path: readonly string[], className: string, children: ReactNode) => ReactNode;
}

const linkClass = "font-mono text-primary hover:underline";

function Refs({ ids, links, separator = ", " }: { ids: readonly string[]; links: SymbolPageLinks; separator?: string }) {
  return (
    <>
      {ids.map((id, index) => (
        <span key={id}>
          {index > 0 && separator}
          {links.get(id) ? links.symbol(id, linkClass, shortName(id)) : <span className="font-mono text-foreground">{shortName(id)}</span>}
        </span>
      ))}
    </>
  );
}

/** The last segment of a doc id: `collections.iteration.Iterator` is shown as `Iterator`. */
const shortName = (id: string) => {
  const name = id.split("::").pop()!.split("#")[0]!;
  return name.endsWith(":class") ? `${name.slice(0, -":class".length).split(".").pop()!} class` : name.split(".").pop()!;
};

/** Conformances, metaclass and ancestry of a class, as a quiet definition list (spec 05 §3.2). */
function RelationshipStrip({ symbol, links }: { symbol: ApiSymbol; links: SymbolPageLinks }) {
  const rows = stripRows(symbol, links.get);
  if (rows.length === 0) return null;
  return (
    <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-6 gap-y-1 text-sm">
      {rows.map((row) => (
        <div key={row.label} className="contents">
          <dt className="text-muted-foreground">{row.label}</dt>
          <dd>
            {row.text !== undefined ? (
              <span className="font-mono">{row.text}</span>
            ) : row.ids.length > STRIP_COLLAPSE_AFTER ? (
              <details>
                <summary className="cursor-pointer">{row.ids.length} {row.label === "Conforms to" ? "traits" : "ancestors"}</summary>
                <Refs ids={row.ids} links={links} separator={row.label === "Hierarchy" ? " › " : ", "} />
              </details>
            ) : (
              <Refs ids={row.ids} links={links} separator={row.label === "Hierarchy" ? " › " : ", "} />
            )}
          </dd>
        </div>
      ))}
    </dl>
  );
}

/**
 * The local hierarchy as two plain ordered lists, an instance lane and a class lane (spec 06 §8).
 * Lists need no script, so the same markup is the static-site fallback for the graph view.
 */
function HierarchySection({ symbol, links }: { symbol: ApiSymbol; links: SymbolPageLinks }) {
  if (!hasHierarchy(symbol)) return null;
  const instanceId = symbol.kind === "metaclass" ? symbol.id.replace(/:class$/, "") : symbol.id;
  const instance = links.get(instanceId);
  const meta = symbol.kind === "metaclass" ? symbol : instance?.metaclass ? links.get(instance.metaclass) : undefined;
  const lanes = [
    { label: "Instance side", chain: instance ? ancestorChain(instance, links.get) : [] },
    { label: "Class side", chain: meta ? ancestorChain(meta, links.get) : [] },
  ].filter((lane) => lane.chain.length > 1);
  if (lanes.length === 0) return null;
  return (
    <section id="hierarchy" className="mt-10">
      <h2 className="mb-3 border-b pb-2 text-xl font-semibold tracking-tight">Hierarchy</h2>
      <div className="grid gap-6 sm:grid-cols-2">
        {lanes.map((lane) => (
          <div key={lane.label}>
            <h3 className="mb-1 text-sm text-muted-foreground">{lane.label}</h3>
            <ol className="text-sm">
              {lane.chain.map((id, depth) => (
                <li key={id} style={{ paddingLeft: `${depth * 0.75}rem` }} className={id === symbol.id || id === instanceId ? "font-semibold" : undefined}>
                  {links.get(id) && id !== symbol.id ? links.symbol(id, linkClass, shortName(id)) : <span className="font-mono">{shortName(id)}</span>}
                </li>
              ))}
            </ol>
          </div>
        ))}
      </div>
    </section>
  );
}

function RefSection({ id, title, ids, links }: { id: string; title: string; ids: readonly string[]; links: SymbolPageLinks }) {
  if (ids.length === 0) return null;
  return (
    <section id={id} className="mt-10">
      <h2 className="mb-3 border-b pb-2 text-xl font-semibold tracking-tight">{title}</h2>
      <p className="text-sm"><Refs ids={ids} links={links} /></p>
    </section>
  );
}

/** The declaration page of one symbol, shared by the default-package and package routes. */
export function SymbolPage({ symbol, links }: { symbol: ApiSymbol; links: SymbolPageLinks }) {
  const groups = memberSections(symbol);
  const toc = tocEntries(symbol, groups);
  const inlineDeclarations = (symbol.kind === "data" || symbol.kind === "enum")
    ? symbol.members.filter((member) => ["variant", "component", "field"].includes(member.kind))
    : [];
  return (
    <ApiBasePathContext.Provider value={links.basePath}>
      <ReferencesContext.Provider value={links.references}>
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
          <div className="mt-3 rounded-lg border bg-muted/50 px-4 py-3">
            <SemanticSignature signature={symbol.signature} />
            {inlineDeclarations.length > 0 && (
              <div className="mt-4 space-y-4">
                {inlineDeclarations.map((member) => (
                  <div key={member.anchor} id={member.anchor} className="scroll-mt-6">
                    <a href={`#${member.anchor}`} className="font-mono text-sm font-medium text-primary hover:underline">{member.name}</a>
                    {member.summary && <p className="mt-1 text-sm text-muted-foreground">{member.summary}</p>}
                    {member.body && <div className="mt-1 text-sm"><DocumentationBody>{member.body}</DocumentationBody></div>}
                    <DocumentationDirectives params={member.params} typeParamDocs={member.typeParamDocs} returns={member.returns} raises={member.raises} seeAlso={member.seeAlso} />
                  </div>
                ))}
              </div>
            )}
          </div>
          <RelationshipStrip symbol={symbol} links={links} />
          <section id="overview" className="mt-5">
            {symbol.deprecated && <p className="mb-3 text-sm text-amber-700 dark:text-amber-300">Deprecated: {symbol.deprecated}</p>}
            {symbol.summary ? <p className="text-base">{symbol.summary}</p> : !symbol.body && <p className="text-sm text-muted-foreground">No documentation has been written for this declaration.</p>}
            <div className="mt-3"><DocumentationBody>{symbol.body}</DocumentationBody></div>
            <DocumentationDirectives params={symbol.params} typeParamDocs={symbol.typeParamDocs} returns={symbol.returns} raises={symbol.raises} seeAlso={symbol.seeAlso} />
            {symbol.source && <p className="mt-3 font-mono text-xs text-muted-foreground">{symbol.source.path}:{symbol.source.line}</p>}
          </section>
          {groups.map((group) => <MemberList key={group.id} id={group.id} title={group.title} members={group.members} selfReceiver={symbol.kind !== "metaclass"} />)}
          <HierarchySection symbol={symbol} links={links} />
          <RefSection id="subclasses" title="Subclasses" ids={symbol.subclasses} links={links} />
          <RefSection id="implemented-by" title="Implemented by" ids={symbol.implementedBy} links={links} />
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
        </article>
        <PageToc items={toc} />
      </div>
      </ReferencesContext.Provider>
    </ApiBasePathContext.Provider>
  );
}
