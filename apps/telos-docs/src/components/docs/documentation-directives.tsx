import type { ApiSymbol } from "~/schema/api-docs";
import { usePackageView } from "./package-context";
import { DocumentationBody } from "./documentation-body";

type Directives = Pick<ApiSymbol, "params" | "typeParamDocs" | "returns" | "raises" | "seeAlso">;

/** Renders callable documentation directives as visible sections beneath their declaration. */
export function DocumentationDirectives({ params, typeParamDocs, returns, raises, seeAlso }: Directives) {
  const view = usePackageView();
  if (params.length === 0 && typeParamDocs.length === 0 && !returns && raises.length === 0 && seeAlso.length === 0) return null;

  return (
    <div className="mt-3 space-y-3 text-sm">
      {typeParamDocs.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">Type parameters</h3>
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            {typeParamDocs.map((param) => (
              <div key={param.name} className="contents">
                <dt className="font-mono text-[13px]">{param.name}</dt>
                <dd className="text-muted-foreground"><DocumentationBody>{param.description}</DocumentationBody></dd>
              </div>
            ))}
          </dl>
        </section>
      )}
      {params.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">Parameters</h3>
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            {params.map((param) => (
              <div key={param.name} className="contents">
                <dt className="font-mono text-[13px]">{param.name}</dt>
                <dd className="text-muted-foreground"><DocumentationBody>{param.description}</DocumentationBody></dd>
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
            {raises.map((raise, index) => {
              const { label, target, url } = raise.reference;
              const reference = target && view.symbolsById.has(target)
                ? <a className="font-mono text-primary hover:underline" href={`${view.basePath}/api/${encodeURIComponent(target)}`}>{label}</a>
                : url && /^https?:\/\//i.test(url)
                  ? <a className="font-mono text-primary hover:underline" href={url} rel="noopener noreferrer" target="_blank">{label}</a>
                  : <code>{label}</code>;
              return (
                <li key={`${label}-${index}`}>
                  {reference}
                  {raise.description && <div className="ml-2 text-muted-foreground">— <DocumentationBody>{raise.description}</DocumentationBody></div>}
                </li>
              );
            })}
          </ul>
        </section>
      )}
      {seeAlso.length > 0 && (
        <section>
          <h3 className="mb-1 font-medium">See also</h3>
          <ul className="space-y-1">
            {seeAlso.map((ref, index) => {
              const { label, target, url } = ref;
              const reference = target && view.symbolsById.has(target)
                ? <a className="font-mono text-primary hover:underline" href={`${view.basePath}/api/${encodeURIComponent(target)}`}>{label}</a>
                : url && /^https?:\/\//i.test(url)
                  ? <a className="font-mono text-primary hover:underline" href={url} rel="noopener noreferrer" target="_blank">{label}</a>
                  : <code>{label}</code>;
              return <li key={`${label}-${index}`}>{reference}</li>;
            })}
          </ul>
        </section>
      )}
    </div>
  );
}
