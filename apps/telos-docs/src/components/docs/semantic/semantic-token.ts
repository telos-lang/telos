import React, { createContext, useContext } from "react";
import type { Reference, Span } from "~/schema/api-docs";
import { apiHrefForEntityKey } from "~/lib/bundle";
import { cn } from "~/lib/utils";
import { ReferenceHoverCard } from "../reference-card";
import { tokenRoleClass, type TokenRole } from "./semantic-token-roles";

export { ALL_TOKEN_ROLES, tokenRoleClass, type TokenRole } from "./semantic-token-roles";

export const ApiBasePathContext = createContext<string | null>(null);
export const ReferencesContext = createContext<ReadonlyMap<string, Reference>>(new Map());

const spanRole: Record<Span["kind"], TokenRole> = {
  keyword: "keyword",
  identifier: "declaration",
  punctuation: "punctuation",
  type: "nominalType",
  typeParameter: "typeParameter",
  parameter: "parameter",
  constraint: "kind",
  modifier: "mutability",
  literal: "literal",
  operator: "operator",
  text: "space",
  groupStart: "space",
  groupEnd: "space",
  break: "space",
};

const linkClass = "underline decoration-dotted underline-offset-4 hover:decoration-solid";

/** One compiler-authored signature atom, with its route and hover identity taken from typed data. */
export function SemanticToken({ span }: { span: Span }): React.JSX.Element {
  const basePath = useContext(ApiBasePathContext);
  const references = useContext(ReferencesContext);
  const role = spanRole[span.kind];
  const classes = cn(tokenRoleClass[role], (span.targetEntityKey || span.target || span.anchor) && linkClass);
  const reference = span.ref ? references.get(span.ref) : undefined;
  const href = span.anchor
    ? `#${span.anchor}`
    : span.targetEntityKey
      ? apiHrefForEntityKey(span.targetEntityKey, basePath ?? "")
      : span.target
        ? `${basePath ?? ""}/api/${encodeURIComponent(span.target)}`
        : undefined;

  const atom = (extra: React.HTMLAttributes<HTMLElement> = {}) => href
    ? React.createElement("a", { href, className: classes, "data-token-role": role, ...extra }, span.text)
    : reference
      ? React.createElement("span", { tabIndex: 0, className: cn(classes, "cursor-help underline decoration-dotted underline-offset-4"), "data-token-role": role, ...extra }, span.text)
      : React.createElement("span", { className: classes, "data-token-role": role, ...extra }, span.text);

  return reference
    ? React.createElement(ReferenceHoverCard, { reference, children: (props) => atom(props) })
    : React.createElement("span", { className: "contents" }, atom());
}
