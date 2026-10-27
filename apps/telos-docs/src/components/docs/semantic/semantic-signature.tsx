import { useEffect, useMemo, useRef, useState } from "react";
import { wrapSignature, type GroupRole, type SignatureElement } from "./wrap";
import type { Span } from "~/schema/api-docs";
import { cn } from "~/lib/utils";
import { ApiBasePathContext, ReferencesContext, SemanticToken } from "./semantic-token";

export { ApiBasePathContext, ReferencesContext } from "./semantic-token";

/**
 * Base path of the package whose symbols are being rendered (for example
 * `/packages/util/0.2.0`). Null means the default package at the root routes.
 */
/** Width of one monospace column at the signature's 13px size, in pixels. */
const COLUMN_PX = 7.8;
const DEFAULT_COLUMNS = 88;

/** The layout stream of `signature`; each token's `ref` carries its span index so lines can be drawn from the spans. */
export function layoutElements(signature: readonly Span[]): SignatureElement[] {
  return signature.map((span, index): SignatureElement => {
    if (span.kind === "groupStart") return { t: "gs", role: (span.group ?? "declaration") as GroupRole };
    if (span.kind === "groupEnd") return { t: "ge" };
    if (span.kind === "break") return { t: "br", flat: span.text };
    return { t: "tok", role: "punctuation", text: span.text, ref: String(index) };
  });
}

/** Renders a signature's semantic spans, wrapped to the available width; type spans link only when the compiler resolved a target. */
export function SemanticSignature({ signature, className }: { signature: Span[]; className?: string }) {
  const box = useRef<HTMLElement>(null);
  const [columns, setColumns] = useState(DEFAULT_COLUMNS);
  useEffect(() => {
    const element = box.current;
    if (!element || typeof ResizeObserver === "undefined") return;
    const measure = () => setColumns(Math.max(30, Math.floor(element.clientWidth / COLUMN_PX)));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  const lines = useMemo(() => wrapSignature(layoutElements(signature), columns), [signature, columns]);

  return (
    <code ref={box} className={cn("block overflow-x-auto whitespace-pre font-mono text-[13px] leading-6", className)}>
      {lines.map((line, row) => (
        <span key={row} className="block">
          {" ".repeat(line.indent * 2)}
          {line.tokens.map((token, column) => (token.ref === undefined ? <span key={column}>{token.text}</span> : <SemanticToken key={column} span={signature[Number(token.ref)]!} />))}
        </span>
      ))}
    </code>
  );
}
