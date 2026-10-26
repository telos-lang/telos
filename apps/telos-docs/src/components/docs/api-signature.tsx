import { Link } from "@tanstack/react-router";
import type { Span } from "~/schema/api-docs";
import { cn } from "~/lib/utils";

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
  return (
    <code className={cn("block overflow-x-auto whitespace-pre font-mono text-[13px] leading-6", className)}>
      {signature.map((span, index) =>
        span.target ? (
          <Link key={index} to="/api/$symbol" params={{ symbol: span.target }} className={cn(spanClass[span.kind], "underline decoration-dotted underline-offset-4 hover:decoration-solid")}>
            {span.text}
          </Link>
        ) : (
          <span key={index} className={spanClass[span.kind]}>
            {span.text}
          </span>
        ),
      )}
    </code>
  );
}
