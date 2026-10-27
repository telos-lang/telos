import ReactMarkdown from "react-markdown";
import { apiHrefForEntityKey } from "~/lib/bundle";
import { usePackageView } from "./package-context";

const EXTERNAL = /^https?:\/\//i;

/** Inert Markdown: no raw HTML, links limited to known symbols and http(s). */
export function DocumentationBody({ children }: { children: string }) {
  const view = usePackageView();
  if (!children.trim()) return null;
  return (
    <div className="prose-doc">
      <ReactMarkdown
        components={{
          a({ href = "", children }) {
            const entityPrefix = "https://telosdoc.invalid/api-entity/";
            if (href.startsWith(entityPrefix)) {
              try {
                const identityKey = decodeURIComponent(href.slice(entityPrefix.length));
                const target = apiHrefForEntityKey(identityKey, view.basePath);
                if (target) return <a href={target}>{children}</a>;
                return <span>{children}</span>;
              } catch {
                return <span>{children}</span>;
              }
            }
            if (view.symbolsById.has(href)) return <a href={`${view.basePath}/api/${encodeURIComponent(href)}`}>{children}</a>;
            if (EXTERNAL.test(href)) return <a href={href} rel="noopener noreferrer" target="_blank">{children}</a>;
            return <span>{children}</span>;
          },
        }}
      >
        {children}
      </ReactMarkdown>
    </div>
  );
}
