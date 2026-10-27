import { apiHrefForEntityKey } from "~/lib/bundle";
import type { ApiSymbol, Member } from "~/schema/api-docs";
import { usePackageView } from "./package-context";
import { DocumentationBody } from "./documentation-body";

type Directives = Pick<ApiSymbol | Member, "params" | "typeParamDocs" | "returns" | "raises" | "seeAlso">;

/** Renders authored directives in the declaration section that owns them. */
export function DocumentationDirectives({ params, typeParamDocs, returns, raises, seeAlso }: Directives) {
  const view = usePackageView();
  if (params.length === 0 && typeParamDocs.length === 0 && !returns && raises.length === 0 && seeAlso.length === 0) return null;

  const reference = (item: { label: string; target?: string; targetEntityKey?: string; url?: string }) => {
    const entityHref = item.targetEntityKey ? apiHrefForEntityKey(item.targetEntityKey, view.basePath) : undefined;
    const localHref = item.target && view.symbolsById.has(item.target)
      ? `${view.basePath}/api/${encodeURIComponent(item.target)}`
      : undefined;
    const href = entityHref ?? localHref;
    if (href) return <a href={href} className="font-mono text-primary hover:underline">{item.label}</a>;
    if (item.url && /^https?:\/\//i.test(item.url)) {
      return <a href={item.url} rel="noopener noreferrer" target="_blank">{item.label}</a>;
    }
    return <code>{item.label}</code>;
  };

  return (
    <div className="mt-3 space-y-3 text-sm">
      {typeParamDocs.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">Type parameters</h3>
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            {typeParamDocs.map((item) => (
              <div key={item.name} className="contents">
                <dt className="font-mono text-[13px]">{item.name}</dt>
                <dd className="text-muted-foreground"><DocumentationBody>{item.description}</DocumentationBody></dd>
              </div>
            ))}
          </dl>
        </section>
      )}
      {params.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">Parameters</h3>
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            {params.map((item) => (
              <div key={item.name} className="contents">
                <dt className="font-mono text-[13px]">{item.name}</dt>
                <dd className="text-muted-foreground"><DocumentationBody>{item.description}</DocumentationBody></dd>
              </div>
            ))}
          </dl>
        </section>
      )}
      {returns && (
        <section>
          <h3 className="mb-1 font-medium">Returns</h3>
          <div className="text-muted-foreground"><DocumentationBody>{returns}</DocumentationBody></div>
        </section>
      )}
      {raises.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">Raises</h3>
          <ul className="space-y-1">
            {raises.map((item, index) => (
              <li key={`${item.label}-${index}`}>
                {reference(item)}
                {item.description && <div className="ml-2 text-muted-foreground">— <DocumentationBody>{item.description}</DocumentationBody></div>}
              </li>
            ))}
          </ul>
        </section>
      )}
      {seeAlso.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">See also</h3>
          <ul className="space-y-1">
            {seeAlso.map((item, index) => <li key={`${item.label}-${index}`}>{reference(item)}</li>)}
          </ul>
        </section>
      )}
    </div>
  );
}
