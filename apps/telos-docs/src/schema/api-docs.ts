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
  targetEntityKey: z.string().min(1).optional(),
  ref: z.string().optional(),
  /** Anchor of a member within the current declaration, for source-shaped data signatures. */
  anchor: z.string().optional(),
});

export const memberKinds = ["field", "variantField", "constructor", "method", "operator", "associatedType", "variant", "component", "staticCase", "typeMember", "property"] as const;

export const declarationShapeSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("module") }),
  z.strictObject({
    kind: z.literal("class"),
    effectiveSuperclass: z.string().min(1).nullable(),
    superclassOrigin: z.enum(["explicit", "implicitObject", "root"]),
    metaclass: z.string().min(1),
  }),
  z.strictObject({ kind: z.literal("metaclass"), instanceClass: z.string().min(1), effectiveSuperclass: z.string().min(1) }),
  z.strictObject({ kind: z.literal("dataProduct") }),
  z.strictObject({ kind: z.literal("dataSum") }),
  z.strictObject({ kind: z.literal("trait"), refines: z.array(z.string().min(1)) }),
  z.strictObject({ kind: z.literal("typeAlias") }),
  z.strictObject({ kind: z.literal("constant") }),
  z.strictObject({ kind: z.literal("function") }),
]);

const documentationReferenceSchema = z.object({ label: z.string(), target: z.string().optional(), targetEntityKey: z.string().min(1).optional(), url: z.string().optional() });
const documentationParamSchema = z.object({ name: z.string(), description: z.string() });
const documentationTypeParamSchema = z.object({ name: z.string(), description: z.string() });
const documentationRaiseSchema = z.object({ label: z.string(), target: z.string().optional(), targetEntityKey: z.string().min(1).optional(), url: z.string().optional(), description: z.string() });
const exampleSchema = z.object({ title: z.string().optional(), code: z.string(), language: z.string().default(""), mode: z.enum(["run", "noRun", "compileFail", "ignore"]).optional() });
const memberFlagsSchema = z.object({ abstract: z.boolean().default(false), final: z.boolean().default(false), native: z.boolean().default(false), primitive: z.boolean().default(false) }).default({ abstract: false, final: false, native: false, primitive: false });

export const memberSchema = z.object({
  /** Opaque canonical API entity key serialized from the artifact's stable ref. */
  identityKey: z.string().min(1),
  /** Doc id: the owner's id, `#`, then the anchor. */
  id: z.string().min(1),
  /** Stable anchor, unique within the symbol page. */
  anchor: z.string().min(1),
  group: z.enum(["fields", "classFields", "constructors", "methods", "operators", "associatedTypes", "variants", "conformances", "bindings", "components", "staticCases", "typeMembers", "properties"]),
  kind: z.enum(memberKinds),
  /** Canonical semantic parent, used to retain variant-field ownership in the rendered bundle. */
  parentEntityKey: z.string().min(1).optional(),
  side: z.enum(["instance", "class"]).optional(),
  /** Set by the compiler for stored fields; the renderer never infers it from signature text. */
  mutability: z.enum(["mutable", "immutable"]).optional(),
  typeProvenance: z.enum(["declared", "compilerInferred", "trustedNative", "generated", "unknown", "dynamic"]).optional(),
  flags: memberFlagsSchema,
  name: z.string().min(1),
  signature: z.array(spanSchema),
  summary: z.string().default(""),
  body: z.string().default(""),
  params: z.array(documentationParamSchema).default([]),
  typeParamDocs: z.array(documentationTypeParamSchema).default([]),
  returns: z.string().optional(),
  raises: z.array(documentationRaiseSchema).default([]),
  seeAlso: z.array(documentationReferenceSchema).default([]),
  examples: z.array(exampleSchema).default([]),
  deprecated: z.string().optional(),
});

export const relationshipSchema = z.object({
  source: z.string(),
  target: z.string(),
  sourceEntityKey: z.string().min(1),
  targetEntityKey: z.string().min(1),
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
  /** Opaque canonical API entity key serialized from the artifact's stable ref. */
  identityKey: z.string().min(1),
  id: z.string().min(1),
  /** Module path segments, empty for the root module. */
  module: z.array(z.string()),
  name: z.string().min(1),
  /** Canonical declaration forms and kinds. */
  kind: z.enum(["class", "metaclass", "trait", "data", "alias", "function", "constant"]),
  shape: declarationShapeSchema,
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
  examples: z.array(exampleSchema).default([]),
  seeAlso: z.array(documentationReferenceSchema).default([]),
  source: z.object({ path: z.string(), line: z.number().int().positive() }).optional(),
  relationships: z.array(relationshipSchema).default([]),
});

export const moduleSchema = z.object({
  path: z.array(z.string()),
  identityKey: z.string().min(1).optional(),
  summary: z.string().default(""),
  body: z.string().default(""),
});

/** Every kind a signature reference can name. */
export const referenceKinds = [
  "declaration",
  "module",
  "class",
  "metaclass",
  "trait",
  "data",
  "alias",
  "function",
  "constant",
  "field",
  "variantField",
  "component",
  "variant",
  "constructor",
  "method",
  "operator",
  "property",
  "associatedType",
  "typeMember",
  "staticCase",
  "staticDomain",
  "moduleBinding",
  "typeParameter",
  "kind",
  "foundation",
] as const;

const graphNodeKinds = ["class", "metaclass", "trait", "data", "alias", "function", "constant", "foundation"] as const;

/** How a reference resolves: local page, another package in the collection, or identity only. */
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
  identityKey: z.string().min(1),
  kind: z.enum(graphNodeKinds),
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
  lattice: z.enum(["top", "bottom", "outside"]).optional(),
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


export const graphSchema = z.object({
  nodes: z.array(graphNodeSchema),
  edges: z.array(relationshipSchema),
  modes: z.array(z.enum(["object", "lattice", "traits", "combined"])),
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
  graph: graphSchema.optional(),
  referenceIndex: z.array(referenceSchema).default([]),
  searchDocuments: z.array(searchDocumentSchema).default([]),
}).superRefine((bundle, context) => {
  const owners = new Set<string>();
  for (const symbol of bundle.symbols) {
    if (symbol.identityKey) {
      owners.add(symbol.identityKey);
    }
    const expectedShape = symbol.kind === "class" ? "class"
      : symbol.kind === "metaclass" ? "metaclass"
      : symbol.kind === "trait" ? "trait"
      : symbol.kind === "data" ? ["dataProduct", "dataSum"]
      : symbol.kind === "alias" ? "typeAlias"
      : symbol.kind === "constant" ? "constant"
      : symbol.kind === "function" ? "function"
      : undefined;
    if (Array.isArray(expectedShape) ? !expectedShape.includes(symbol.shape.kind) : expectedShape !== symbol.shape.kind) {
      context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape"], message: "declaration kind and shape disagree" });
    }
    const shape = symbol.shape;
    if (symbol.kind === "class" && shape.kind === "class") {
      const hasMetaclassEdge = bundle.relationships.some((edge) => edge.kind === "metaclassOf" && edge.sourceEntityKey === symbol.identityKey && edge.targetEntityKey === shape.metaclass);
      const metaclass = bundle.symbols.find((candidate) => candidate.identityKey === shape.metaclass);
      if (!hasMetaclassEdge || metaclass?.kind !== "metaclass" || metaclass.shape.kind !== "metaclass" || metaclass.shape.instanceClass !== symbol.identityKey) {
        context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape", "metaclass"], message: "class metaclass relation is missing or inconsistent" });
      }
      const superclass = bundle.relationships.find((edge) => edge.kind === "inherits" && edge.sourceEntityKey === symbol.identityKey);
      if (shape.effectiveSuperclass ? superclass?.targetEntityKey !== shape.effectiveSuperclass : superclass !== undefined) {
        context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape", "effectiveSuperclass"], message: "class superclass shape disagrees with inheritance relationships" });
      }
      if ((shape.superclassOrigin === "root") !== (shape.effectiveSuperclass === null)) {
        context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape", "superclassOrigin"], message: "class superclass origin disagrees with effective superclass" });
      }
    }
    if (symbol.kind === "metaclass" && shape.kind === "metaclass") {
      const hasInstanceClass = bundle.relationships.some((edge) => edge.kind === "metaclassOf" && edge.targetEntityKey === symbol.identityKey && edge.sourceEntityKey === shape.instanceClass);
      if (!hasInstanceClass) context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape", "instanceClass"], message: "metaclass has no matching instance class relation" });
      const superclass = bundle.relationships.find((edge) => edge.kind === "inherits" && edge.sourceEntityKey === symbol.identityKey);
      if (superclass?.targetEntityKey !== shape.effectiveSuperclass) {
        context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape", "effectiveSuperclass"], message: "metaclass superclass shape disagrees with inheritance relationships" });
      }
    }
    if (symbol.kind === "trait" && shape.kind === "trait") {
      const refinements = bundle.relationships.filter((edge) => edge.kind === "refines" && edge.sourceEntityKey === symbol.identityKey).map((edge) => edge.targetEntityKey).sort();
      if (JSON.stringify([...shape.refines].sort()) !== JSON.stringify(refinements)) {
        context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "shape", "refines"], message: "trait refinement shape disagrees with relationships" });
      }
    }
    for (const [memberIndex, member] of symbol.members.entries()) {
      if (member.identityKey) owners.add(member.identityKey);
      const storage = member.kind === "field" && ["fields", "classFields"].includes(member.group);
      const component = member.kind === "component" && member.group === "components";
      if (member.kind === "variantField") {
        const parent = symbol.members.find((candidate) => candidate.identityKey === member.parentEntityKey);
        if (member.group !== "fields" || parent?.kind !== "variant") {
          context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "members", memberIndex, "parentEntityKey"], message: "variant fields require a typed Variant parent in the same data declaration" });
        }
      }
      if (storage && !member.mutability) context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "members", memberIndex, "mutability"], message: "stored fields require mutability metadata" });
      if (component && member.mutability !== "immutable") context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "members", memberIndex, "mutability"], message: "data components must be immutable" });
      if (!storage && !component && member.mutability) context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "members", memberIndex, "mutability"], message: "only stored fields and immutable data components carry mutability metadata" });
      if (member.group === "classFields" && member.side !== "class") context.addIssue({ code: "custom", path: ["symbols", bundle.symbols.indexOf(symbol), "members", memberIndex, "side"], message: "class fields must be class-side" });
    }
  }
  const referenceIds = new Set(bundle.referenceIndex.map((reference) => reference.id));
  for (const [symbolIndex, symbol] of bundle.symbols.entries()) {
    if (symbol.identityKey && !referenceIds.has(symbol.identityKey)) context.addIssue({ code: "custom", path: ["symbols", symbolIndex, "identityKey"], message: "symbol has no reference-index entry" });
    for (const [memberIndex, member] of symbol.members.entries()) {
      if (member.identityKey && !referenceIds.has(member.identityKey)) context.addIssue({ code: "custom", path: ["symbols", symbolIndex, "members", memberIndex, "identityKey"], message: "member has no reference-index entry" });
    }
  }
  for (const [index, relationship] of bundle.relationships.entries()) {
    if (!referenceIds.has(relationship.sourceEntityKey)) context.addIssue({ code: "custom", path: ["relationships", index, "sourceEntityKey"], message: "relationship source has no reference-index entry" });
    if (!referenceIds.has(relationship.targetEntityKey)) context.addIssue({ code: "custom", path: ["relationships", index, "targetEntityKey"], message: "relationship target has no reference-index entry" });
  }
  for (const [index, relationship] of bundle.graph?.edges.entries() ?? []) {
    if (!referenceIds.has(relationship.sourceEntityKey)) context.addIssue({ code: "custom", path: ["graph", "edges", index, "sourceEntityKey"], message: "graph edge source has no reference-index entry" });
    if (!referenceIds.has(relationship.targetEntityKey)) context.addIssue({ code: "custom", path: ["graph", "edges", index, "targetEntityKey"], message: "graph edge target has no reference-index entry" });
  }
  for (const [index, symbol] of bundle.symbols.entries()) {
    const shapeReferences = symbol.shape.kind === "class"
      ? [symbol.shape.metaclass, ...(symbol.shape.effectiveSuperclass ? [symbol.shape.effectiveSuperclass] : [])]
      : symbol.shape.kind === "metaclass"
        ? [symbol.shape.instanceClass, symbol.shape.effectiveSuperclass]
        : symbol.shape.kind === "trait" ? symbol.shape.refines : [];
    for (const identity of shapeReferences) {
      if (!referenceIds.has(identity)) context.addIssue({ code: "custom", path: ["symbols", index, "shape"], message: "declaration shape target has no reference-index entry" });
    }
  }
  for (const [index, node] of bundle.graph?.nodes.entries() ?? []) {
    if (!referenceIds.has(node.identityKey)) context.addIssue({ code: "custom", path: ["graph", "nodes", index, "identityKey"], message: "graph node has no reference-index entry" });
    if (node.kind === "foundation") {
      const reference = bundle.referenceIndex.find((candidate) => candidate.id === node.identityKey);
      const expectedLattice = node.displayName === "Any" ? "top" : node.displayName === "Never" ? "bottom" : node.displayName === "Dynamic" ? "outside" : undefined;
      if (reference?.kind !== "foundation" || node.lattice !== expectedLattice) {
        context.addIssue({ code: "custom", path: ["graph", "nodes", index], message: "foundation graph node has an invalid identity or lattice role" });
      }
    } else if (node.lattice !== undefined) {
      context.addIssue({ code: "custom", path: ["graph", "nodes", index, "lattice"], message: "only foundation nodes may declare a lattice role" });
    }
  }
  for (const [index, reference] of bundle.referenceIndex.entries()) {
    if (reference.state === "local" && !owners.has(reference.id)) context.addIssue({ code: "custom", path: ["referenceIndex", index, "state"], message: "local reference has no documentable symbol or member" });
  }
  const searchIds = new Set(bundle.searchDocuments.map((document) => document.id));
  for (const [index, symbol] of bundle.symbols.entries()) {
    if (!searchIds.has(symbol.id)) context.addIssue({ code: "custom", path: ["searchDocuments"], message: `symbol ${symbol.id} has no search document` });
    for (const member of symbol.members) if (!searchIds.has(member.id)) context.addIssue({ code: "custom", path: ["searchDocuments"], message: `member ${member.id} has no search document` });
  }
  for (const [section, records] of Object.entries({
    roots: bundle.signatureTypes.roots,
    facts: bundle.signatureTypes.facts,
    parameters: bundle.signatureTypes.parameters,
    constraints: bundle.signatureTypes.constraints,
  })) {
    for (const [index, record] of records.entries()) {
      if (!owners.has(record.owner)) context.addIssue({ code: "custom", path: ["signatureTypes", section, index, "owner"], message: "signature record has no retained API owner" });
    }
  }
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
      if (ids.has(member.id)) throw new Error(`duplicate API route id ${member.id}`);
      ids.add(member.id);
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
      if (span.targetEntityKey && !references.has(span.targetEntityKey)) throw new Error(`${where}: unknown entity reference ${span.targetEntityKey}`);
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
      for (const member of symbol.members) allIds.add(member.id);
    }
  }
  for (const bundle of collection.packages) {
    parseBundle(bundle, allIds);
    const identity = `${bundle.package.name}@${bundle.package.version}`;
    if (identities.has(identity)) throw new Error(`duplicate package ${identity}`);
    identities.add(identity);
  }
  const entityPackages = new Map<string, string>();
  const entityPackageNames = new Map<string, string>();
  for (const bundle of collection.packages) {
    const packageIdentity = `${bundle.package.name}@${bundle.package.version}`;
    for (const symbol of bundle.symbols) {
      for (const identity of [symbol.identityKey, ...symbol.members.map((member) => member.identityKey)].filter((value): value is string => Boolean(value))) {
        const previousPackage = entityPackages.get(identity);
        if (previousPackage && previousPackage !== packageIdentity) throw new Error(`duplicate API entity identity ${identity}`);
        entityPackages.set(identity, packageIdentity);
        entityPackageNames.set(identity, bundle.package.name);
      }
    }
  }
  const defaultIdentity = `${collection.defaultPackage.name}@${collection.defaultPackage.version}`;
  if (!identities.has(defaultIdentity)) throw new Error(`default package ${defaultIdentity} is not in the collection`);
  for (const bundle of collection.packages) {
    const packageIdentity = `${bundle.package.name}@${bundle.package.version}`;
    for (const reference of bundle.referenceIndex) {
      const targetPackage = entityPackages.get(reference.id);
      if (reference.state === "external" && targetPackage && targetPackage !== packageIdentity) {
        reference.state = "collection";
        reference.package = entityPackageNames.get(reference.id);
      }
    }
  }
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
