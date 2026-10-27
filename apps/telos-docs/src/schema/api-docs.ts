import { z } from "zod";

/** The only `ApiDocBundle` schema this renderer accepts. */
export const SUPPORTED_SCHEMA = 1;

/** One semantic span of a signature, with a stable entity key when the type resolves. */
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
  targetEntityKey: z.string().min(1).optional(),
});

export const memberKinds = ["field", "constructor", "method", "operator", "associatedType", "variant", "conformance", "binding", "component", "staticCase", "typeMember", "property"] as const;

export const memberSchema = z.object({
  /** Opaque canonical API entity key serialized from the artifact's stable ref. */
  identityKey: z.string().min(1).optional(),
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
  typeParamDocs: z.array(z.object({ name: z.string(), description: z.string() })).default([]),
  returns: z.string().optional(),
  raises: z.array(z.object({ label: z.string(), target: z.string().optional(), targetEntityKey: z.string().min(1).optional(), url: z.string().optional(), description: z.string() })).default([]),
  examples: z.array(z.object({ title: z.string().optional(), code: z.string(), language: z.string().default(""), mode: z.enum(["run", "noRun", "compileFail", "ignore"]).optional() })).default([]),
  seeAlso: z.array(z.object({ label: z.string(), target: z.string().optional(), targetEntityKey: z.string().min(1).optional(), url: z.string().optional() })).default([]),
  deprecated: z.string().optional(),
});

export const relationshipSchema = z.object({
  source: z.string(),
  target: z.string(),
  sourceEntityKey: z.string().min(1).optional(),
  targetEntityKey: z.string().min(1).optional(),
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
  /** Opaque canonical API entity key serialized from the artifact's stable ref. */
  identityKey: z.string().min(1).optional(),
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
  params: z.array(z.object({ name: z.string(), description: z.string() })).default([]),
  typeParamDocs: z.array(z.object({ name: z.string(), description: z.string() })).default([]),
  returns: z.string().optional(),
  raises: z.array(z.object({ label: z.string(), target: z.string().optional(), targetEntityKey: z.string().min(1).optional(), url: z.string().optional(), description: z.string() })).default([]),
  deprecated: z.string().optional(),
  members: z.array(memberSchema).default([]),
  examples: z.array(z.object({ title: z.string().optional(), code: z.string(), language: z.string().default(""), mode: z.enum(["run", "noRun", "compileFail", "ignore"]).optional() })).default([]),
  seeAlso: z.array(z.object({ label: z.string(), target: z.string().optional(), targetEntityKey: z.string().min(1).optional(), url: z.string().optional() })).default([]),
  source: z.object({ path: z.string(), line: z.number().int().positive() }).optional(),
  superclass: z.string().optional(),
  superclassEntityKey: z.string().min(1).optional(),
  conformances: z.array(z.string()).default([]),
  conformanceEntityKeys: z.array(z.string().min(1)).default([]),
  subclasses: z.array(z.string()).default([]),
  subclassEntityKeys: z.array(z.string().min(1)).default([]),
  implementedBy: z.array(z.string()).default([]),
  implementedByEntityKeys: z.array(z.string().min(1)).default([]),
  relationships: z.array(relationshipSchema).default([]),
});

export const moduleSchema = z.object({
  path: z.array(z.string()),
  identityKey: z.string().min(1).optional(),
  summary: z.string().default(""),
  body: z.string().default(""),
});

export const signatureGraphRefSchema = z.union([
  z.strictObject({ Type: z.number().int().nonnegative() }),
  z.strictObject({ Kind: z.number().int().nonnegative() }),
  z.strictObject({ Parameter: z.number().int().nonnegative() }),
  z.strictObject({ Lambda: z.number().int().nonnegative() }),
]);

const signatureUnknownReasonSchema = z.union([
  z.enum(["NoTypeEvidence", "MissingInitializer", "UnannotatedDeclaration", "DynamicMessageSend", "OpaqueNative",
    "RecursiveFixpoint", "UncheckedExpression", "SyntaxError", "UnderconstrainedTypeVariable", "InferenceConflict",
    "InferenceAmbiguous", "InferenceBlocked", "InferenceCancelled", "InferenceBudgetExceeded", "SuppressedByInvalidCause", "ExistentialEscape"]),
  z.strictObject({ UnresolvedName: z.object({ name: z.string() }) }),
]);
const signatureTypeStateSchema = z.union([
  z.enum(["Canonical", "Inference"]),
  z.strictObject({ SelfType: z.object({ value: z.object({ owner: z.unknown(), side: z.enum(["Instance", "Class"]), role: z.enum(["InstanceType", "ReceiverValue"]) }) }) }),
  z.strictObject({ Unknown: z.object({ reason: signatureUnknownReasonSchema }) }),
  z.strictObject({ Dynamic: z.object({ reason: z.enum(["ExplicitEscape", "DynamicRestPack", "RuntimeReflection"]) }) }),
]);
const signatureKnowledgeSchema = z.union([
  z.strictObject({ Declared: z.object({ state: signatureTypeStateSchema, basis: z.enum(["Unspecified", "SourceAnnotation", "NativeSignature", "DeclarationSemantics", "ConstructorSemantics", "InitializerInference", "BodyInference", "ContextualTyping", "PatternDecomposition"]) }) }),
  z.strictObject({ Inferred: z.object({ state: signatureTypeStateSchema, status: z.enum(["Established", "Assumed"]).nullable(), origin: z.enum(["Syntax", "DeclarationSemantics", "ConstructorSemantics", "CallableSignature", "NativeSignature", "DeveloperAnnotation", "GenericInference", "Flow", "FieldLifecycle", "ContextualDerivation", "PatternDecomposition"]).nullable() }) }),
]);
const signatureParameterContractSchema = z.union([
  z.enum(["Fixed", "Unconstrained", "Element", "Lane"]),
  z.strictObject({ Invalid: z.object({ reason: signatureUnknownReasonSchema }) }),
]);

const signatureConstraintTermSchema = z.union([
  z.strictObject({ TypeRoot: z.object({ ordinal: z.number().int().nonnegative() }) }),
  z.strictObject({ SelfType: z.object({ value: z.object({ owner: z.unknown(), side: z.enum(["Instance", "Class"]), role: z.enum(["InstanceType", "ReceiverValue"]) }) }) }),
  z.literal("Inference"),
]);
const signatureConstraintKindSchema = z.union([
  z.strictObject({ Subtype: z.object({ lower: signatureConstraintTermSchema, upper: signatureConstraintTermSchema }) }),
  z.strictObject({ Equivalent: z.object({ left: signatureConstraintTermSchema, right: signatureConstraintTermSchema }) }),
  z.strictObject({ Conforms: z.object({ subject: signatureConstraintTermSchema, trait_owner: z.unknown(), arguments: z.array(z.number().int().nonnegative()) }) }),
]);

export const signatureTypesSchema = z.object({
  graph: z.object({
    types: z.array(z.unknown()), kinds: z.array(z.unknown()), parameters: z.array(z.unknown()),
    current_parameters: z.array(z.number().int().nonnegative()), rows: z.array(z.unknown()),
    families: z.array(z.unknown()), variants: z.array(z.unknown()), static_domains: z.array(z.unknown()),
    static_constructors: z.array(z.unknown()), scoped: z.array(z.unknown()), lambdas: z.array(z.unknown()),
    variance_overrides: z.array(z.unknown()),
  }).nullable(),
  roots: z.array(z.object({ owner: z.string().min(1), role: z.enum([
    "Superclass", "Alias", "GenericParameter", "GenericKind", "ParameterDeclared", "ParameterResolved",
    "ReturnDeclared", "ReturnResolved", "FieldDeclared", "FieldResolved", "Constraint", "ParameterContract",
  ]), ordinal: z.number().int().nonnegative(), value: signatureGraphRefSchema })),
  facts: z.array(z.object({ owner: z.string().min(1), role: z.enum(["ParameterDeclared", "ParameterResolved", "ReturnDeclared", "ReturnResolved", "FieldDeclared", "FieldResolved", "ParameterContract"]), ordinal: z.number().int().nonnegative(), knowledge: signatureKnowledgeSchema })),
  parameters: z.array(z.object({ owner: z.string().min(1), ordinal: z.number().int().nonnegative(), local_name: z.string().min(1), external_label: z.string().nullable(), rest: z.enum(["None", "Positional", "Labeled", "Complete"]), contract: signatureParameterContractSchema })),
  constraints: z.array(z.object({ owner: z.string().min(1), ordinal: z.number().int().nonnegative(), kind: signatureConstraintKindSchema })),
}).superRefine(({ graph, roots, facts, parameters, constraints }, context) => {
  const slot = (owner: string, role: string, ordinal: number) => JSON.stringify([owner, role, ordinal]);
  const rootSlots = new Set<string>();
  for (const [index, root] of roots.entries()) {
    const key = slot(root.owner, root.role, root.ordinal);
    if (rootSlots.has(key)) context.addIssue({ code: "custom", path: ["roots", index], message: "duplicate signature root" });
    rootSlots.add(key);
    const entry = Object.entries(root.value)[0];
    if (!entry || !graph) {
      context.addIssue({ code: "custom", path: ["roots", index], message: "signature root has no graph" });
      continue;
    }
    const [family, id] = entry;
    const nodes = family === "Type" ? graph.types : family === "Kind" ? graph.kinds : family === "Parameter" ? graph.parameters : graph.lambdas;
    if (id >= nodes.length) context.addIssue({ code: "custom", path: ["roots", index], message: "signature root is out of range" });
    const validFamily = root.role === "GenericKind" ? family === "Kind"
      : root.role === "GenericParameter" ? family === "Parameter"
      : root.role === "Alias" ? family === "Type" || family === "Lambda"
      : family === "Type";
    if (!validFamily) context.addIssue({ code: "custom", path: ["roots", index], message: "signature root role and graph family disagree" });
  }
  const factSlots = new Set<string>();
  for (const [index, fact] of facts.entries()) {
    const key = slot(fact.owner, fact.role, fact.ordinal);
    if (factSlots.has(key)) context.addIssue({ code: "custom", path: ["facts", index], message: "duplicate signature fact" });
    factSlots.add(key);
    const declared = "Declared" in fact.knowledge;
    const expectedDeclared = ["ParameterDeclared", "ParameterContract", "ReturnDeclared", "FieldDeclared"].includes(fact.role);
    if (declared !== expectedDeclared) context.addIssue({ code: "custom", path: ["facts", index], message: "signature fact role and knowledge disagree" });
    if ("Declared" in fact.knowledge) {
      if ((fact.knowledge.Declared.state === "Canonical") !== rootSlots.has(key)) context.addIssue({ code: "custom", path: ["facts", index], message: "signature fact and graph root disagree" });
    } else {
      const { state, status, origin } = fact.knowledge.Inferred;
      if ((state === "Canonical") !== rootSlots.has(key)) context.addIssue({ code: "custom", path: ["facts", index], message: "signature fact and graph root disagree" });
      if ((state === "Canonical") !== (status !== null && origin !== null) || (status === null) !== (origin === null)) {
        context.addIssue({ code: "custom", path: ["facts", index], message: "signature inferred evidence is inconsistent" });
      }
    }
  }
  const parameterSlots = new Set<string>();
  for (const [index, parameter] of parameters.entries()) {
    const key = JSON.stringify([parameter.owner, parameter.ordinal]);
    if (parameterSlots.has(key)) context.addIssue({ code: "custom", path: ["parameters", index], message: "duplicate signature parameter" });
    parameterSlots.add(key);
    const fixed = parameter.contract === "Fixed";
    if (fixed !== (parameter.rest === "None")) context.addIssue({ code: "custom", path: ["parameters", index], message: "signature parameter rest and contract disagree" });
    if (!factSlots.has(slot(parameter.owner, "ParameterDeclared", parameter.ordinal))) context.addIssue({ code: "custom", path: ["parameters", index], message: "signature parameter declaration fact is missing" });
    const hasContractFact = factSlots.has(slot(parameter.owner, "ParameterContract", parameter.ordinal));
    const hasContractRoot = rootSlots.has(slot(parameter.owner, "ParameterContract", parameter.ordinal));
    if (((parameter.contract === "Fixed" || parameter.contract === "Element") && !hasContractFact)
      || (parameter.contract === "Lane" && (!hasContractRoot || hasContractFact))
      || ((parameter.contract === "Unconstrained" || typeof parameter.contract === "object") && (hasContractFact || hasContractRoot))) {
      context.addIssue({ code: "custom", path: ["parameters", index], message: "signature parameter contract type is inconsistent" });
    }
  }
  const constraintSlots = new Set<string>();
  const constraintRoots = new Set<string>();
  for (const [index, constraint] of constraints.entries()) {
    const key = JSON.stringify([constraint.owner, constraint.ordinal]);
    if (constraintSlots.has(key)) context.addIssue({ code: "custom", path: ["constraints", index], message: "duplicate signature constraint" });
    constraintSlots.add(key);
    const terms = "Subtype" in constraint.kind ? [constraint.kind.Subtype.lower, constraint.kind.Subtype.upper]
      : "Equivalent" in constraint.kind ? [constraint.kind.Equivalent.left, constraint.kind.Equivalent.right]
      : [constraint.kind.Conforms.subject, ...constraint.kind.Conforms.arguments.map((ordinal) => ({ TypeRoot: { ordinal } }))];
    for (const term of terms) {
      if (typeof term === "object" && "TypeRoot" in term) {
        const root = slot(constraint.owner, "Constraint", term.TypeRoot.ordinal);
        if (!rootSlots.has(root) || constraintRoots.has(root)) context.addIssue({ code: "custom", path: ["constraints", index], message: "constraint operand root is invalid" });
        constraintRoots.add(root);
      }
    }
  }
  for (const [index, root] of roots.entries()) {
    if (root.role === "Constraint" && !constraintRoots.has(slot(root.owner, root.role, root.ordinal))) context.addIssue({ code: "custom", path: ["roots", index], message: "orphaned signature constraint root" });
  }
  for (const [index, fact] of facts.entries()) {
    if (["ParameterDeclared", "ParameterResolved", "ParameterContract"].includes(fact.role) && !parameterSlots.has(JSON.stringify([fact.owner, fact.ordinal]))) {
      context.addIssue({ code: "custom", path: ["facts", index], message: "signature parameter fact has no parameter" });
    }
  }
});

export const apiDocBundleSchema = z.object({
  schema: z.number().int(),
  signatureTypes: signatureTypesSchema,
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
  const signatureOwners = new Set<string>();
  for (const symbol of bundle.symbols) {
    if (symbol.identityKey) signatureOwners.add(symbol.identityKey);
    if (ids.has(symbol.id)) throw new Error(`duplicate symbol id ${symbol.id}`);
    ids.add(symbol.id);
    const anchors = new Set<string>();
    for (const member of symbol.members) {
      if (member.identityKey) signatureOwners.add(member.identityKey);
      if (anchors.has(member.anchor)) throw new Error(`duplicate anchor ${member.anchor} in ${symbol.id}`);
      anchors.add(member.anchor);
    }
  }
  for (const record of [...bundle.signatureTypes.roots, ...bundle.signatureTypes.facts, ...bundle.signatureTypes.parameters, ...bundle.signatureTypes.constraints]) {
    if (!signatureOwners.has(record.owner)) throw new Error("signature record has no retained API owner");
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
  const entityKeys = new Set<string>();
  for (const bundle of collection.packages) {
    parseBundle(bundle, allIds);
    for (const symbol of bundle.symbols) {
      if (!symbol.identityKey) continue;
      if (entityKeys.has(symbol.identityKey)) throw new Error("duplicate API entity identity across packages");
      entityKeys.add(symbol.identityKey);
    }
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
