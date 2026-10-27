import { Link } from "@tanstack/react-router";
import { createContext, useContext } from "react";
import { ReferenceHoverCard } from "~/components/docs/reference-card";
import type { Reference, Span } from "~/schema/api-docs";
import { cn } from "~/lib/utils";

/**
 * Base path of the package whose symbols are being rendered (for example
 * `/packages/util/0.2.0`). Null means the default package at the root routes.
 */
export const ApiBasePathContext = createContext<string | null>(null);

/** The reference index of the bundle being rendered, keyed by doc id; hover cards read it. */
export const ReferencesContext = createContext<ReadonlyMap<string, Reference>>(new Map());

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
  const references = useContext(ReferencesContext);
  const linkClass = "underline decoration-dotted underline-offset-4 hover:decoration-solid";
  return (
    <code className={cn("block overflow-x-auto whitespace-pre font-mono text-[13px] leading-6", className)}>
      {signature.map((span, index) => {
        const classes = cn(spanClass[span.kind], span.target && linkClass);
        const reference = span.ref ? references.get(span.ref) : undefined;
        const atom = (extra: object = {}) =>
          span.target && basePath !== null ? (
            // Package routes link inside their own package; the target was validated against this bundle.
            <a href={`${basePath}/api/${encodeURIComponent(span.target)}`} className={classes} {...extra}>
              {span.text}
            </a>
          ) : span.target ? (
            <Link to="/api/$symbol" params={{ symbol: span.target }} className={classes} {...extra}>
              {span.text}
            </Link>
          ) : reference ? (
            // An external or unlinked reference is still an independently focusable atom.
            <span tabIndex={0} className={cn(classes, "cursor-help underline decoration-dotted underline-offset-4")} {...extra}>
              {span.text}
            </span>
          ) : (
            <span className={classes}>{span.text}</span>
          );
        return reference ? (
          <ReferenceHoverCard key={index} reference={reference}>
            {(props) => atom(props)}
          </ReferenceHoverCard>
        ) : (
          <span key={index} className="contents">{atom()}</span>
        );
      })}
    </code>
  );
}
