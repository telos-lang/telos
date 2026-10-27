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
  "keyword", "declaration", "nominalType", "typeParameter", "kind", "member", "receiver", "parameter", "mutability", "operator", "punctuation", "literal", "space",
] as const;

/** One role-to-style mapping shared by every semantic signature. */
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
