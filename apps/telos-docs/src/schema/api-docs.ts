import { z } from "zod";

/** The only `ApiDocBundle` schema this renderer accepts. */
export const SUPPORTED_SCHEMA = 1;

/** One semantic span of a signature. A `target` is a symbol id when the type resolves. */
export const spanSchema = z.object({
  kind: z.enum([
    "keyword",
    "identifier",
    "punctuation",
    "type",
    "typeParameter",
    "parameter",
    "constraint",
    "modifier",
    "literal",
    "operator",
    "text",
  ]),
  text: z.string(),
  target: z.string().optional(),
});

export const memberKinds = ["field", "constructor", "method", "operator", "associatedType", "variant", "conformance", "binding", "component", "staticCase", "typeMember", "property"] as const;

export const memberSchema = z.object({
  /** Stable anchor, unique within the symbol page. */
  anchor: z.string().min(1),
  group: z.enum(["fields", "constructors", "methods", "operators", "associatedTypes", "variants", "conformances", "bindings", "components", "staticCases", "typeMembers", "properties"]),
  kind: z.enum(memberKinds),
  side: z.enum(["instance", "class"]).optional(),
  name: z.string().min(1),
  signature: z.array(spanSchema),
  summary: z.string().default(""),
  body: z.string().default(""),
  params: z.array(z.object({ name: z.string(), description: z.string() })).default([]),
  returns: z.string().optional(),
  deprecated: z.string().optional(),
});

export const relationshipSchema = z.object({
  source: z.string(),
  target: z.string(),
  kind: z.enum([
    "contains",
    "inherits",
    "conformsTo",
    "refines",
    "requires",
    "implements",
    "overrides",
  ]),
});

export const symbolSchema = z.object({
  id: z.string().min(1),
  /** Module path segments, empty for the root module. */
  module: z.array(z.string()),
  name: z.string().min(1),
  /** Canonical declaration forms and kinds. */
  kind: z.enum(["declaration", "class", "trait", "data", "enum", "alias", "function", "constant", "typeAlias", "module", "property", "method"]),
  typeParams: z.array(z.string()).default([]),
  signature: z.array(spanSchema),
  summary: z.string().default(""),
  body: z.string().default(""),
  deprecated: z.string().optional(),
  members: z.array(memberSchema).default([]),
  examples: z.array(z.object({ title: z.string().optional(), code: z.string() })).default([]),
  seeAlso: z.array(z.object({ label: z.string(), target: z.string().optional(), url: z.string().optional() })).default([]),
  source: z.object({ path: z.string(), line: z.number().int().positive() }).optional(),
  superclass: z.string().optional(),
  conformances: z.array(z.string()).default([]),
  subclasses: z.array(z.string()).default([]),
  implementedBy: z.array(z.string()).default([]),
  relationships: z.array(relationshipSchema).default([]),
});

export const moduleSchema = z.object({
  path: z.array(z.string()),
  summary: z.string().default(""),
  body: z.string().default(""),
});

export const apiDocBundleSchema = z.object({
  schema: z.number().int(),
  package: z.object({
    name: z.string().min(1),
    version: z.string().min(1),
    summary: z.string().default(""),
    readme: z.string().default(""),
  }),
  coverage: z.object({ documented: z.number().int().nonnegative(), total: z.number().int().nonnegative() }),
  modules: z.array(moduleSchema),
  symbols: z.array(symbolSchema),
  relationships: z.array(relationshipSchema).default([]),
});

export type Span = z.infer<typeof spanSchema>;
export type Member = z.infer<typeof memberSchema>;
export type Relationship = z.infer<typeof relationshipSchema>;
export type ApiSymbol = z.infer<typeof symbolSchema>;
export type ApiModule = z.infer<typeof moduleSchema>;
export type ApiDocBundle = z.infer<typeof apiDocBundleSchema>;

/** Version of the multi-package renderer input owned by the documentation app. */
export const COLLECTION_SCHEMA = 1;

/** A resolved package bundle in a documentation collection. */
export const documentationCollectionSchema = z.object({
  schema: z.literal(COLLECTION_SCHEMA),
  defaultPackage: z.object({ name: z.string().min(1), version: z.string().min(1) }),
  packages: z.array(apiDocBundleSchema).min(1),
});

export type DocumentationCollection = z.infer<typeof documentationCollectionSchema>;

/** Parses untrusted JSON; fails loudly with the schema versions when they differ. */
export function parseBundle(input: unknown, knownIds?: Set<string>): ApiDocBundle {
  const version = (input as { schema?: unknown } | null)?.schema;
  if (version !== SUPPORTED_SCHEMA) {
    throw new Error(`expected ApiDocBundle schema ${SUPPORTED_SCHEMA}, received schema ${String(version)}`);
  }
  const bundle = apiDocBundleSchema.parse(input);
  const ids = new Set<string>();
  for (const symbol of bundle.symbols) {
    if (ids.has(symbol.id)) throw new Error(`duplicate symbol id ${symbol.id}`);
    ids.add(symbol.id);
    const anchors = new Set<string>();
    for (const member of symbol.members) {
      if (anchors.has(member.anchor)) throw new Error(`duplicate anchor ${member.anchor} in ${symbol.id}`);
      anchors.add(member.anchor);
    }
  }
  const check = (spans: Span[], where: string) => {
    for (const span of spans) {
      if (span.target && !ids.has(span.target)) {
        if (knownIds) {
          if (!knownIds.has(span.target)) {
            // Degrade gracefully to unlinked text rather than throwing a validation error
            delete span.target;
          }
        } else {
          throw new Error(`${where}: unknown link target ${span.target}`);
        }
      }
    }
  };
  for (const symbol of bundle.symbols) {
    check(symbol.signature, symbol.id);
    for (const member of symbol.members) check(member.signature, `${symbol.id}#${member.anchor}`);
  }
  return bundle;
}

/** Parses a resolved package collection and rejects duplicate package identities. */
export function parseCollection(input: unknown): DocumentationCollection {
  const collection = documentationCollectionSchema.parse(input);
  const identities = new Set<string>();
  const allIds = new Set<string>();
  for (const bundle of collection.packages) {
    for (const symbol of bundle.symbols) {
      allIds.add(symbol.id);
    }
  }
  for (const bundle of collection.packages) {
    parseBundle(bundle, allIds);
    const identity = `${bundle.package.name}@${bundle.package.version}`;
    if (identities.has(identity)) throw new Error(`duplicate package ${identity}`);
    identities.add(identity);
  }
  const defaultIdentity = `${collection.defaultPackage.name}@${collection.defaultPackage.version}`;
  if (!identities.has(defaultIdentity)) throw new Error(`default package ${defaultIdentity} is not in the collection`);
  return collection;
}

/** Accepts either the legacy single-package input or a renderer-owned collection. */
export function parseDocumentationInput(input: unknown): { collection?: DocumentationCollection; bundle: ApiDocBundle } {
  if (typeof input === "object" && input !== null && "packages" in input) {
    const collection = parseCollection(input);
    const identity = `${collection.defaultPackage.name}@${collection.defaultPackage.version}`;
    const bundle = collection.packages.find((candidate) => `${candidate.package.name}@${candidate.package.version}` === identity)!;
    return { collection, bundle };
  }
  return { bundle: parseBundle(input) };
}
