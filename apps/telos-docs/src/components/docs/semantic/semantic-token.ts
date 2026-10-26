import React from "react";

export type TokenRole =
  | "keyword"
  | "declaration"
  | "nominalType"
  | "typeParameter"
  | "kind"
  | "member"
  | "receiver"
  | "parameter"
  | "mutability"
  | "operator"
  | "punctuation"
  | "literal"
  | "space";

export const ALL_TOKEN_ROLES: readonly TokenRole[] = [
  "keyword",
  "declaration",
  "nominalType",
  "typeParameter",
  "kind",
  "member",
  "receiver",
  "parameter",
  "mutability",
  "operator",
  "punctuation",
  "literal",
  "space",
] as const;

/**
 * Maps each semantic token role to its Tailwind utility classes using `--syntax-*` tokens.
 * As required by DS-I11 and AT-UI-4, every token role has an explicit mapping.
 */
export const tokenRoleClass: Record<TokenRole, string> = {
  keyword: "text-syntax-keyword font-medium",
  declaration: "text-syntax-declaration font-semibold",
  nominalType: "text-syntax-type",
  typeParameter: "text-syntax-type-parameter italic",
  kind: "text-syntax-kind font-medium",
  member: "text-syntax-member",
  receiver: "text-syntax-receiver font-medium",
  parameter: "text-foreground",
  mutability: "text-syntax-mutability font-medium",
  operator: "text-syntax-operator font-medium",
  punctuation: "text-syntax-punctuation",
  literal: "text-syntax-literal",
  space: "",
};

export interface SemanticTokenProps {
  role: TokenRole;
  text: string;
  reference?: string;
  className?: string;
}

/**
 * Renders an individual token styled according to its semantic role.
 */
export function SemanticToken({ role, text, reference: _reference, className }: SemanticTokenProps): React.JSX.Element {
  const roleClasses = tokenRoleClass[role] ?? "";
  const combined = className ? `${roleClasses} ${className}` : roleClasses;

  if (role === "space") {
    return React.createElement("span", null, text);
  }

  return React.createElement("span", { className: combined }, text);
}
