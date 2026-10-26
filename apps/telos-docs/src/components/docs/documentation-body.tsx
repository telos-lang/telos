import { Link } from "@tanstack/react-router";
import ReactMarkdown from "react-markdown";
import { symbolsById } from "~/lib/bundle";

const EXTERNAL = /^https?:\/\//i;

/** Inert Markdown: no raw HTML, links limited to known symbols and http(s). */
export function DocumentationBody({ children }: { children: string }) {
  if (!children.trim()) return null;
  return (
    <div className="prose-doc">
      <ReactMarkdown
        components={{
          a({ href = "", children }) {
            if (symbolsById.has(href)) return <Link to="/api/$symbol" params={{ symbol: href }}>{children}</Link>;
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
