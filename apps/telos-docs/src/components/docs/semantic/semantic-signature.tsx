import { Link } from "@tanstack/react-router";
import { createContext, useContext, useEffect, useMemo, useRef, useState } from "react";
import { wrapSignature, type GroupRole, type SignatureElement } from "./wrap";
import { ReferenceHoverCard } from "../reference-card";
import type { Reference, Span } from "~/schema/api-docs";
import { cn } from "~/lib/utils";
import { apiHrefForEntityKey } from "~/lib/bundle";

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
  groupStart: "",
  groupEnd: "",
  break: "",
};

const linkClass = "underline decoration-dotted underline-offset-4 hover:decoration-solid";

/** One signature atom: a link when the bundle publishes its target, a focusable hover card when it only has a reference. */
export function SemanticToken({ span }: { span: Span }) {
  const basePath = useContext(ApiBasePathContext);
  const references = useContext(ReferencesContext);
  const classes = cn(spanClass[span.kind], (span.targetEntityKey || span.target || span.anchor) && linkClass);
  const reference = span.ref ? references.get(span.ref) : undefined;
  const entityHref = span.targetEntityKey ? apiHrefForEntityKey(span.targetEntityKey, basePath ?? "") : undefined;
  const atom = (extra: object = {}) =>
    span.anchor ? (
      <a href={`#${span.anchor}`} className={classes} {...extra}>{span.text}</a>
    ) : entityHref ? (
      <a href={entityHref} className={classes} {...extra}>{span.text}</a>
    ) : span.target && basePath !== null ? (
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
  return reference ? <ReferenceHoverCard reference={reference}>{(props) => atom(props)}</ReferenceHoverCard> : <span className="contents">{atom()}</span>;
}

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
