import { z } from "zod";

/** The only `ApiDocBundle` schema this renderer accepts. */
export const SUPPORTED_SCHEMA = 2;

/**
 * One semantic span of a signature. A `target` is a symbol id the bundle publishes and links to;
 * a `ref` is a doc id that is always present in `referenceIndex`, at worst as an `external` entry.
 */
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
    // Layout structure for width-aware wrapping: a group opens with its role, a break reads as its flat text.
    "groupStart",
    "groupEnd",
    "break",
  ]),
  text: z.string(),
  group: z.string().optional(),
  target: z.string().optional(),
  ref: z.string().optional(),
  /** Anchor of a member within the current declaration, for source-shaped data signatures. */
  anchor: z.string().optional(),
});

export const memberKinds = ["field", "constructor", "method", "operator", "associatedType", "variant", "conformance", "binding", "component", "staticCase", "typeMember", "property"] as const;

const documentationReferenceSchema = z.object({ label: z.string(), target: z.string().optional(), url: z.string().optional() });
const documentationParamSchema = z.object({ name: z.string(), description: z.string() });
const documentationTypeParamSchema = z.object({ name: z.string(), description: z.string() });
const documentationRaiseSchema = z.object({ reference: documentationReferenceSchema, description: z.string() });

export const memberSchema = z.object({
  /** Doc id: the owner's id, `#`, then the anchor. */
  id: z.string().min(1),
  /** Stable anchor, unique within the symbol page. */
  anchor: z.string().min(1),
  group: z.enum(["fields", "constructors", "methods", "operators", "associatedTypes", "variants", "conformances", "bindings", "components", "staticCases", "typeMembers", "properties"]),
  kind: z.enum(memberKinds),
  side: z.enum(["instance", "class"]).optional(),
  /** Set by the compiler for stored fields; the renderer never infers it from signature text. */
  mutability: z.enum(["mutable", "immutable"]).optional(),
  typeProvenance: z.enum(["declared", "compilerInferred", "trustedNative", "generated", "unknown", "dynamic"]).optional(),
  name: z.string().min(1),
  signature: z.array(spanSchema),
  summary: z.string().default(""),
  body: z.string().default(""),
  params: z.array(documentationParamSchema).default([]),
  typeParamDocs: z.array(documentationTypeParamSchema).default([]),
  returns: z.string().optional(),
  raises: z.array(documentationRaiseSchema).default([]),
  seeAlso: z.array(documentationReferenceSchema).default([]),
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
    "metaclassOf",
    "instanceOf",
    "subtypes",
  ]),
});

export const symbolSchema = z.object({
  id: z.string().min(1),
  /** Module path segments, empty for the root module. */
  module: z.array(z.string()),
  name: z.string().min(1),
  /** Canonical declaration forms and kinds. */
  kind: z.enum(["declaration", "class", "metaclass", "trait", "data", "enum", "alias", "function", "constant", "typeAlias", "module", "property", "method"]),
  typeParams: z.array(z.string()).default([]),
  signature: z.array(spanSchema),
  summary: z.string().default(""),
  body: z.string().default(""),
  params: z.array(documentationParamSchema).default([]),
  typeParamDocs: z.array(documentationTypeParamSchema).default([]),
  returns: z.string().optional(),
  raises: z.array(documentationRaiseSchema).default([]),
  deprecated: z.string().optional(),
  members: z.array(memberSchema).default([]),
  examples: z.array(z.object({ title: z.string().optional(), code: z.string() })).default([]),
  seeAlso: z.array(z.object({ label: z.string(), target: z.string().optional(), url: z.string().optional() })).default([]),
  source: z.object({ path: z.string(), line: z.number().int().positive() }).optional(),
  superclass: z.string().optional(),
  /** Doc id of the class's metaclass page. */
  metaclass: z.string().optional(),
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

/** Every kind a signature reference can name. */
export const referenceKinds = [
  "module",
  "class",
  "metaclass",
  "trait",
  "data",
  "alias",
  "function",
  "constant",
  "field",
  "component",
  "variant",
  "method",
  "associatedType",
  "typeParameter",
  "kind",
  "foundation",
] as const;

/** How a reference resolves: `local` is defined in this bundle, `external` is known by identity only. */
export const referenceStates = ["local", "collection", "external"] as const;

export const referenceSchema = z.object({
  id: z.string().min(1),
  displayName: z.string(),
  qualifiedName: z.string(),
  kind: z.enum(referenceKinds),
  state: z.enum(referenceStates),
  /** Defining package, for declaration-owned targets. */
  package: z.string().optional(),
  summary: z.string().optional(),
  compactSignature: z.array(spanSchema).optional(),
  relationLine: z.string().optional(),
});

export const searchDocumentSchema = z.object({
  id: z.string().min(1),
  kind: z.string(),
  displayName: z.string(),
  qualifiedName: z.string(),
  module: z.array(z.string()),
  memberOf: z.string().optional(),
  summary: z.string().optional(),
  tokens: z.array(z.string()),
});

/** One node of the explorer graph; counts and headline are precomputed so the client needs no symbol lookups. */
export const graphNodeSchema = z.object({
  id: z.string().min(1),
  kind: z.enum(referenceKinds),
  displayName: z.string(),
  qualifiedName: z.string(),
  module: z.array(z.string()).default([]),
  package: z.string(),
  counts: z
    .object({
      storage: z.number(),
      instanceMethods: z.number(),
      classMethods: z.number(),
      components: z.number(),
      variants: z.number(),
      requirements: z.number(),
    })
    .partial()
    .optional(),
  headline: z.string().optional(),
  /** Published by the compiler; the renderer never decides lattice position. */
  lattice: z.enum(["top", "bottom", "inside", "outside"]).optional(),
});

export const graphSchema = z.object({
  nodes: z.array(graphNodeSchema),
  edges: z.array(relationshipSchema),
  modes: z.array(z.enum(["object", "lattice", "traits", "combined"])),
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
  graph: graphSchema.optional(),
  referenceIndex: z.array(referenceSchema).default([]),
  searchDocuments: z.array(searchDocumentSchema).default([]),
});

export type Reference = z.infer<typeof referenceSchema>;
export type SearchDocument = z.infer<typeof searchDocumentSchema>;
export type Span = z.infer<typeof spanSchema>;
export type Member = z.infer<typeof memberSchema>;
export type Graph = z.infer<typeof graphSchema>;
export type GraphNode = z.infer<typeof graphNodeSchema>;
export type Relationship = z.infer<typeof relationshipSchema>;
export type ApiSymbol = z.infer<typeof symbolSchema>;
export type ApiModule = z.infer<typeof moduleSchema>;
export type ApiDocBundle = z.infer<typeof apiDocBundleSchema>;

/** Version of the multi-package renderer input owned by the documentation app. */
export const COLLECTION_SCHEMA = 2;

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
  const references = new Set<string>();
  for (const reference of bundle.referenceIndex) {
    if (references.has(reference.id)) throw new Error(`duplicate reference ${reference.id}`);
    references.add(reference.id);
  }
  const check = (spans: Span[], where: string) => {
    for (const span of spans) {
      if (span.target && !ids.has(span.target) && !knownIds?.has(span.target)) {
        throw new Error(`${where}: unknown link target ${span.target}`);
      }
      // Every reference has an index entry, at worst `external`; a missing one is a producer bug.
      if (span.ref && !references.has(span.ref)) throw new Error(`${where}: unknown reference ${span.ref}`);
    }
  };
  for (const symbol of bundle.symbols) {
    check(symbol.signature, symbol.id);
    for (const member of symbol.members) check(member.signature, `${symbol.id}#${member.anchor}`);
  }
  for (const reference of bundle.referenceIndex) {
    if (reference.compactSignature) check(reference.compactSignature, `reference ${reference.id}`);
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
