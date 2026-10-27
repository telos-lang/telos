import { Link } from "@tanstack/react-router";
import { createContext, useContext } from "react";
import type { Span } from "~/schema/api-docs";
import { apiHrefForEntityKey } from "~/lib/bundle";
import { cn } from "~/lib/utils";

/**
 * Base path of the package whose symbols are being rendered (for example
 * `/packages/util/0.2.0`). Null means the default package at the root routes.
 */
export const ApiBasePathContext = createContext<string | null>(null);

const spanClass: Record<Span["kind"], string> = {
  keyword: "text-api-class font-medium",
  identifier: "text-foreground font-medium",
  punctuation: "text-muted-foreground",
  type: "text-api-type",
  typeParameter: "text-api-alias italic",
  parameter: "text-foreground",
  constraint: "text-api-type font-medium",
  modifier: "text-api-constant font-medium",
  literal: "text-api-constant",
  operator: "text-api-function font-medium",
  text: "",
};

/** Renders structured signature spans; type spans link only when the compiler resolved a target. */
export function ApiSignature({ signature, className }: { signature: Span[]; className?: string }) {
  const basePath = useContext(ApiBasePathContext);
  const linkClass = "underline decoration-dotted underline-offset-4 hover:decoration-solid";
  return (
    <code className={cn("block overflow-x-auto whitespace-pre font-mono text-[13px] leading-6", className)}>
      {signature.map((span, index) => {
        const entityHref = span.targetEntityKey ? apiHrefForEntityKey(span.targetEntityKey, basePath ?? "") : undefined;
        if (entityHref) {
          return (
            <a key={index} href={entityHref} className={cn(spanClass[span.kind], linkClass)}>
              {span.text}
            </a>
          );
        }
        if (span.target && basePath !== null) {
          // Legacy route targets remain supported for bundles without stable signature references.
          return (
            <a key={index} href={`${basePath}/api/${encodeURIComponent(span.target)}`} className={cn(spanClass[span.kind], linkClass)}>
              {span.text}
            </a>
          );
        }
        if (span.target) {
          return (
            <Link key={index} to="/api/$symbol" params={{ symbol: span.target }} className={cn(spanClass[span.kind], linkClass)}>
              {span.text}
            </Link>
          );
        }
        return (
          <span key={index} className={spanClass[span.kind]}>
            {span.text}
          </span>
        );
      })}
    </code>
  );
}
