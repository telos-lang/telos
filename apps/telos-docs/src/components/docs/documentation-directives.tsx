import { apiHrefForEntityKey } from "~/lib/bundle";
import type { ApiSymbol, Member } from "~/schema/api-docs";
import { usePackageView } from "./package-context";

type Directives = Pick<ApiSymbol, "params" | "typeParamDocs" | "returns" | "raises"> | Pick<Member, "params" | "typeParamDocs" | "returns" | "raises">;

/** Renders the authored parameter, return, and raised-error documentation. */
export function DocumentationDirectives({ params, typeParamDocs, returns, raises }: Directives) {
  const view = usePackageView();
  if (params.length === 0 && typeParamDocs.length === 0 && !returns && raises.length === 0) return null;

  return (
    <div className="mt-3 space-y-2 text-sm">
      {(params.length > 0 || typeParamDocs.length > 0) && (
        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
          {[...typeParamDocs.map((item) => ({ ...item, prefix: "type " })), ...params.map((item) => ({ ...item, prefix: "" }))].map((item, index) => (
            <div key={`${item.prefix}${item.name}-${index}`} className="contents">
              <dt className="font-mono text-[13px]">{item.prefix}{item.name}</dt>
              <dd className="text-muted-foreground">{item.description}</dd>
            </div>
          ))}
        </dl>
      )}
      {returns && <p><span className="font-medium">Returns</span> <span className="text-muted-foreground">{returns}</span></p>}
      {raises.length > 0 && (
        <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
          {raises.map((item, index) => {
            const entityHref = item.targetEntityKey ? apiHrefForEntityKey(item.targetEntityKey, view.basePath) : undefined;
            const localHref = item.target && view.symbolsById.has(item.target) ? `${view.basePath}/api/${encodeURIComponent(item.target)}` : undefined;
            const href = entityHref ?? localHref;
            return (
              <div key={`${item.label}-${index}`} className="contents">
                <dt className="font-mono text-[13px]">Raises</dt>
                <dd className="text-muted-foreground">
                  {href ? <a href={href} className="font-mono text-primary hover:underline">{item.label}</a> : item.url ? <a href={item.url} rel="noopener noreferrer" target="_blank">{item.label}</a> : item.label}
                  {item.description && <> — {item.description}</>}
                </dd>
              </div>
            );
          })}
        </dl>
      )}
    </div>
  );
}
