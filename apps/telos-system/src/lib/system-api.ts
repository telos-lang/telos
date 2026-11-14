import { z } from "zod";

/** The system API is deliberately same-origin and versioned. */
export const SYSTEM_API_BASE_PATH = "/_telos/system/v1/";

/** Identity keys are opaque host-issued values, never names or display paths. */
export const packageIdentityKeySchema = z.string().min(1).brand<"PackageIdentityKey">();
export type PackageIdentityKey = z.infer<typeof packageIdentityKeySchema>;

export const moduleIdentityKeySchema = z.string().min(1).brand<"ModuleIdentityKey">();
export type ModuleIdentityKey = z.infer<typeof moduleIdentityKeySchema>;

export const declarationIdentityKeySchema = z.string().min(1).brand<"DeclarationIdentityKey">();
export type DeclarationIdentityKey = z.infer<typeof declarationIdentityKeySchema>;

export const callableIdentityKeySchema = z.string().min(1).brand<"CallableIdentityKey">();
export type CallableIdentityKey = z.infer<typeof callableIdentityKeySchema>;

export const staticConstantIdentityKeySchema = z.string().min(1).brand<"StaticConstantIdentityKey">();
export type StaticConstantIdentityKey = z.infer<typeof staticConstantIdentityKeySchema>;

export const artifactProductIdentityKeySchema = z.string().min(1).brand<"ArtifactProductIdentityKey">();
export type ArtifactProductIdentityKey = z.infer<typeof artifactProductIdentityKeySchema>;

export const memberIdentityKeySchema = z.string().min(1).brand<"MemberIdentityKey">();
export type MemberIdentityKey = z.infer<typeof memberIdentityKeySchema>;

/** Only heterogeneous published relation edges accept this union of canonical static keys. */
export const canonicalIdentityKeySchema = z.union([
  packageIdentityKeySchema,
  moduleIdentityKeySchema,
  declarationIdentityKeySchema,
  callableIdentityKeySchema,
  staticConstantIdentityKeySchema,
  memberIdentityKeySchema,
  artifactProductIdentityKeySchema,
]);
export type CanonicalIdentityKey = z.infer<typeof canonicalIdentityKeySchema>;

export const environmentIdSchema = z.string().min(1).brand<"EnvironmentId">();
export type EnvironmentId = z.infer<typeof environmentIdSchema>;

export const sessionIdSchema = z
  .string()
  .min(1)
  .max(256)
  .refine((value) => value !== "." && value !== ".." && !/[\\/\u0000-\u001f\u007f]/u.test(value), {
    message: "Session identifiers must be a single opaque path segment.",
  })
  .brand<"SessionId">();
export type SessionId = z.infer<typeof sessionIdSchema>;

export const snapshotVersionSchema = z.string().min(1).brand<"SnapshotVersion">();
export type SnapshotVersion = z.infer<typeof snapshotVersionSchema>;

export const runtimeVersionSchema = z.string().min(1).brand<"RuntimeVersion">();
export type RuntimeVersion = z.infer<typeof runtimeVersionSchema>;

/** Session-scoped object identities are separate from canonical static identities. */
export const runtimeIdentityKeySchema = z.string().min(1).brand<"RuntimeIdentityKey">();
export type RuntimeIdentityKey = z.infer<typeof runtimeIdentityKeySchema>;

/** JSON-shaped values are retained without imposing a browser-side semantic model. */
export const jsonValueSchema = z.json();
export type JsonValue = z.infer<typeof jsonValueSchema>;

export const packageChoiceSchema = z.strictObject({
  identityKey: packageIdentityKeySchema,
  name: z.string().min(1),
  version: z.string().min(1),
});
export type PackageChoice = z.infer<typeof packageChoiceSchema>;

export const environmentSchema = z.strictObject({
  environmentId: environmentIdSchema,
  label: z.string().min(1),
  packages: z.array(packageChoiceSchema),
});
export type Environment = z.infer<typeof environmentSchema>;

export const environmentCatalogSchema = z.strictObject({
  environments: z.array(environmentSchema),
});
export type EnvironmentCatalog = z.infer<typeof environmentCatalogSchema>;

export const createSessionRequestSchema = z.strictObject({
  environmentId: environmentIdSchema,
  rootPackageIdentityKey: packageIdentityKeySchema,
});
export type CreateSessionRequest = z.infer<typeof createSessionRequestSchema>;

export const systemSessionSchema = z.strictObject({
  sessionId: sessionIdSchema,
  environmentId: environmentIdSchema,
  rootPackageIdentityKey: packageIdentityKeySchema,
  snapshotVersion: snapshotVersionSchema,
  runtimeVersion: runtimeVersionSchema,
});
export type SystemSession = z.infer<typeof systemSessionSchema>;

export const browserPackageSchema = packageChoiceSchema;
export type BrowserPackage = z.infer<typeof browserPackageSchema>;

export const browserModuleSchema = z.strictObject({
  identityKey: moduleIdentityKeySchema,
  packageIdentityKey: packageIdentityKeySchema,
  path: z.array(z.string()),
});
export type BrowserModule = z.infer<typeof browserModuleSchema>;

export const nominalBrowserDeclarationKindSchema = z.enum([
  "class",
  "metaclass",
  "trait",
  "dataProduct",
  "dataSum",
  "typeAlias",
]);
export type NominalBrowserDeclarationKind = z.infer<typeof nominalBrowserDeclarationKindSchema>;

export const browserDeclarationKindSchema = z.enum([
  "class",
  "metaclass",
  "trait",
  "dataProduct",
  "dataSum",
  "typeAlias",
  "function",
  "constant",
]);
export type BrowserDeclarationKind = z.infer<typeof browserDeclarationKindSchema>;

const nominalBrowserDeclarationSchema = z.strictObject({
  identityKey: declarationIdentityKeySchema,
  packageIdentityKey: packageIdentityKeySchema,
  moduleIdentityKey: moduleIdentityKeySchema,
  name: z.string().min(1),
  kind: nominalBrowserDeclarationKindSchema,
});

const functionBrowserDeclarationSchema = z.strictObject({
  identityKey: callableIdentityKeySchema,
  packageIdentityKey: packageIdentityKeySchema,
  moduleIdentityKey: moduleIdentityKeySchema,
  name: z.string().min(1),
  kind: z.literal("function"),
});

const constantBrowserDeclarationSchema = z.strictObject({
  identityKey: staticConstantIdentityKeySchema,
  packageIdentityKey: packageIdentityKeySchema,
  moduleIdentityKey: moduleIdentityKeySchema,
  name: z.string().min(1),
  kind: z.literal("constant"),
});

export const browserDeclarationSchema = z.union([
  nominalBrowserDeclarationSchema,
  functionBrowserDeclarationSchema,
  constantBrowserDeclarationSchema,
]);
export type BrowserDeclaration = z.infer<typeof browserDeclarationSchema>;
export type NominalBrowserDeclaration = z.infer<typeof nominalBrowserDeclarationSchema>;

const signatureUnknownReasonSchema = z.union([
  z.enum([
    "NoTypeEvidence",
    "MissingInitializer",
    "UnannotatedDeclaration",
    "DynamicMessageSend",
    "OpaqueNative",
    "RecursiveFixpoint",
    "UncheckedExpression",
    "SyntaxError",
    "UnderconstrainedTypeVariable",
    "InferenceConflict",
    "InferenceAmbiguous",
    "InferenceBlocked",
    "InferenceCancelled",
    "InferenceBudgetExceeded",
    "SuppressedByInvalidCause",
    "ExistentialEscape",
  ]),
  z.strictObject({ UnresolvedName: z.strictObject({ name: z.string() }) }),
]);
export type SignatureUnknownReason = z.infer<typeof signatureUnknownReasonSchema>;

export const signatureEvidenceSchema = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("declared"),
    basis: z.enum([
      "Unspecified",
      "SourceAnnotation",
      "NativeSignature",
      "DeclarationSemantics",
      "ConstructorSemantics",
      "InitializerInference",
      "BodyInference",
      "ContextualTyping",
      "PatternDecomposition",
    ]),
  }),
  z.strictObject({
    kind: z.literal("inferred"),
    status: z.enum(["Established", "Assumed"]).nullable(),
    origin: z.enum([
      "Syntax",
      "DeclarationSemantics",
      "ConstructorSemantics",
      "CallableSignature",
      "NativeSignature",
      "DeveloperAnnotation",
      "GenericInference",
      "Flow",
      "FieldLifecycle",
      "ContextualDerivation",
      "PatternDecomposition",
    ]).nullable(),
  }),
]);
export type SignatureEvidence = z.infer<typeof signatureEvidenceSchema>;

export const signatureTypeReferenceSchema = z.strictObject({
  declarationIdentityKey: declarationIdentityKeySchema,
  displayLabel: z.string(),
});
export type SignatureTypeReference = z.infer<typeof signatureTypeReferenceSchema>;

/** Host-presented type text is display-only; references and evidence carry its meaning. */
export const publishedTypeFactSchema = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("known"),
    displayText: z.string(),
    references: z.array(signatureTypeReferenceSchema),
    evidence: signatureEvidenceSchema,
  }),
  z.strictObject({
    kind: z.literal("unknown"),
    reason: signatureUnknownReasonSchema,
    displayText: z.string().optional(),
    evidence: signatureEvidenceSchema.optional(),
  }),
  z.strictObject({
    kind: z.literal("dynamic"),
    reason: z.enum(["ExplicitEscape", "DynamicRestPack", "RuntimeReflection"]),
    displayText: z.string().optional(),
    evidence: signatureEvidenceSchema.optional(),
  }),
]);
export type PublishedTypeFact = z.infer<typeof publishedTypeFactSchema>;

export const callableSelectorSchema = z.strictObject({
  base: z.union([
    z.strictObject({ kind: z.literal("named"), name: z.string().min(1) }),
    z.strictObject({ kind: z.literal("subscript") }),
  ]),
  kind: z.enum(["Getter", "Setter", "Method", "SubscriptGet", "SubscriptSet"]),
  slots: z.array(z.union([
    z.strictObject({ kind: z.literal("positional") }),
    z.strictObject({ kind: z.literal("label"), name: z.string().min(1) }),
  ])),
});
export type CallableSelector = z.infer<typeof callableSelectorSchema>;

export const callableParameterViewSchema = z.strictObject({
  ordinal: z.number().int().nonnegative(),
  localName: z.string(),
  externalLabel: z.string().nullable(),
  rest: z.enum(["None", "Positional", "Labeled", "Complete"]),
  contract: z.union([
    z.enum(["Fixed", "Unconstrained", "Element", "Lane"]),
    z.strictObject({ Invalid: z.strictObject({ reason: signatureUnknownReasonSchema }) }),
  ]),
  declaredType: publishedTypeFactSchema,
  /** Present for a rest-lane contract whose type is distinct from declaredType. */
  contractType: publishedTypeFactSchema.optional(),
});
export type CallableParameterView = z.infer<typeof callableParameterViewSchema>;

export const callableSignatureViewSchema = z.strictObject({
  kind: z.literal("callable"),
  side: z.enum(["Instance", "Class"]),
  selector: callableSelectorSchema,
  parameters: z.array(callableParameterViewSchema),
  declaredReturn: publishedTypeFactSchema,
  inferredReturn: publishedTypeFactSchema.optional(),
  returnValidation: z.union([
    z.enum(["NotApplicable", "Unchecked", "Refuted", "Blocked", "DynamicBoundary"]),
    z.strictObject({ Satisfied: z.enum(["Established", "Assumed"]) }),
  ]),
});
export type CallableSignatureView = z.infer<typeof callableSignatureViewSchema>;

export const fieldSignatureViewSchema = z.strictObject({
  kind: z.literal("field"),
  side: z.enum(["Instance", "Class"]),
  mutable: z.boolean(),
  declaredType: publishedTypeFactSchema,
});
export type FieldSignatureView = z.infer<typeof fieldSignatureViewSchema>;

export const memberSignatureViewSchema = z.discriminatedUnion("kind", [
  callableSignatureViewSchema,
  fieldSignatureViewSchema,
]);
export type MemberSignatureView = z.infer<typeof memberSignatureViewSchema>;

export const browserMemberKindSchema = z.enum([
  "field",
  "variantField",
  "constructor",
  "method",
  "operator",
  "associatedType",
  "variant",
  "component",
  "staticCase",
  "typeMember",
  "property",
]);
export type BrowserMemberKind = z.infer<typeof browserMemberKindSchema>;

export const browserMemberSchema = z.strictObject({
  identityKey: memberIdentityKeySchema,
  ownerIdentityKey: declarationIdentityKeySchema,
  parentIdentityKey: memberIdentityKeySchema.optional(),
  packageIdentityKey: packageIdentityKeySchema,
  moduleIdentityKey: moduleIdentityKeySchema,
  name: z.string().min(1),
  kind: browserMemberKindSchema,
  signature: memberSignatureViewSchema.nullable(),
});
export type BrowserMember = z.infer<typeof browserMemberSchema>;

/** These are separate published relations; one kind is never inferred from another. */
export const browserRelationKindSchema = z.enum([
  "contains",
  "classInheritance",
  "metaclassInheritance",
  "metaclassOf",
  "instanceOf",
  "properSubtype",
  "traitConformance",
  "traitRefinement",
  "traitRequirement",
  "traitImplementation",
  "memberOverride",
]);
export type BrowserRelationKind = z.infer<typeof browserRelationKindSchema>;

export const browserRelationSchema = z.strictObject({
  sourceIdentityKey: canonicalIdentityKeySchema,
  targetIdentityKey: canonicalIdentityKeySchema,
  kind: browserRelationKindSchema,
});
export type BrowserRelation = z.infer<typeof browserRelationSchema>;

export const browserArtifactProductSchema = z.strictObject({
  identityKey: artifactProductIdentityKeySchema,
  packageIdentityKey: packageIdentityKeySchema,
  kind: z.string().min(1),
  label: z.string().min(1),
});
export type BrowserArtifactProduct = z.infer<typeof browserArtifactProductSchema>;

export const browserSnapshotSchema = z.strictObject({
  snapshotVersion: snapshotVersionSchema,
  packages: z.array(browserPackageSchema),
  modules: z.array(browserModuleSchema),
  declarations: z.array(browserDeclarationSchema),
  members: z.array(browserMemberSchema),
  relations: z.array(browserRelationSchema),
  artifactProducts: z.array(browserArtifactProductSchema),
});
export type BrowserSnapshot = z.infer<typeof browserSnapshotSchema>;

const declarationRelationKindSchema = z.enum([
  "classInheritance",
  "metaclassInheritance",
  "metaclassOf",
  "instanceOf",
  "properSubtype",
  "traitConformance",
  "traitRefinement",
  "traitRequirement",
  "traitImplementation",
]);

export const semanticRelationQuerySchema = z.discriminatedUnion("relationKind", [
  z.strictObject({
    kind: z.literal("relationCheck"),
    relationKind: declarationRelationKindSchema,
    sourceIdentityKey: declarationIdentityKeySchema,
    targetIdentityKey: declarationIdentityKeySchema,
  }),
  z.strictObject({
    kind: z.literal("relationCheck"),
    relationKind: z.literal("memberOverride"),
    sourceIdentityKey: memberIdentityKeySchema,
    targetIdentityKey: memberIdentityKeySchema,
  }),
]);
export type SemanticRelationQuery = z.infer<typeof semanticRelationQuerySchema>;

export const semanticQuerySchema = z.union([
  z.strictObject({
    kind: z.literal("declarationLookup"),
    declarationIdentityKey: declarationIdentityKeySchema,
  }),
  z.strictObject({
    kind: z.literal("memberLookup"),
    memberIdentityKey: memberIdentityKeySchema,
  }),
  semanticRelationQuerySchema,
  z.strictObject({
    kind: z.literal("conformanceCheck"),
    typeIdentityKey: declarationIdentityKeySchema,
    traitIdentityKey: declarationIdentityKeySchema,
  }),
]);
export type SemanticQuery = z.infer<typeof semanticQuerySchema>;

export const artifactProductQuerySchema = z.strictObject({
  kind: z.literal("productInspection"),
  packageIdentityKey: packageIdentityKeySchema,
  productIdentityKey: artifactProductIdentityKeySchema,
});
export type ArtifactProductQuery = z.infer<typeof artifactProductQuerySchema>;

export const queryRequestSchema = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("semantic"),
    expectedSnapshotVersion: snapshotVersionSchema,
    query: semanticQuerySchema,
  }),
  z.strictObject({
    kind: z.literal("artifact"),
    expectedSnapshotVersion: snapshotVersionSchema,
    query: artifactProductQuerySchema,
  }),
]);
export type SystemQuery = z.infer<typeof queryRequestSchema>;

export const semanticMemberSchema = browserMemberSchema;
export type SemanticMember = z.infer<typeof semanticMemberSchema>;

/** A known result carries a tag and canonical identities instead of display-text inference. */
export const knownRelationValueSchema = z.discriminatedUnion("relationKind", [
  z.strictObject({
    kind: z.literal("relation"),
    relationKind: declarationRelationKindSchema,
    sourceIdentityKey: declarationIdentityKeySchema,
    targetIdentityKey: declarationIdentityKeySchema,
    holds: z.boolean(),
  }),
  z.strictObject({
    kind: z.literal("relation"),
    relationKind: z.literal("memberOverride"),
    sourceIdentityKey: memberIdentityKeySchema,
    targetIdentityKey: memberIdentityKeySchema,
    holds: z.boolean(),
  }),
]);
export type KnownRelationValue = z.infer<typeof knownRelationValueSchema>;

export const knownQueryValueSchema = z.union([
  z.strictObject({ kind: z.literal("declaration"), declaration: browserDeclarationSchema }),
  z.strictObject({ kind: z.literal("member"), member: semanticMemberSchema }),
  knownRelationValueSchema,
  z.strictObject({
    kind: z.literal("conformance"),
    typeIdentityKey: declarationIdentityKeySchema,
    traitIdentityKey: declarationIdentityKeySchema,
    conforms: z.boolean(),
  }),
  z.strictObject({
    kind: z.literal("artifactProduct"),
    packageIdentityKey: packageIdentityKeySchema,
    productIdentityKey: artifactProductIdentityKeySchema,
    value: jsonValueSchema,
  }),
]);
export type KnownQueryValue = z.infer<typeof knownQueryValueSchema>;

export const queryResponseSchema = z.discriminatedUnion("outcome", [
  z.strictObject({
    outcome: z.literal("known"),
    snapshotVersion: snapshotVersionSchema,
    value: knownQueryValueSchema,
  }),
  z.strictObject({
    outcome: z.literal("unknown"),
    snapshotVersion: snapshotVersionSchema,
    reason: z.string().optional(),
  }),
  z.strictObject({
    outcome: z.literal("unavailable"),
    snapshotVersion: snapshotVersionSchema,
    reason: z.string().optional(),
  }),
  z.strictObject({
    outcome: z.literal("blocked"),
    snapshotVersion: snapshotVersionSchema,
    reason: z.string().optional(),
  }),
  z.strictObject({
    outcome: z.literal("cancelled"),
    snapshotVersion: snapshotVersionSchema,
    reason: z.string().optional(),
  }),
  z.strictObject({
    outcome: z.literal("budgetExceeded"),
    snapshotVersion: snapshotVersionSchema,
    reason: z.string().optional(),
  }),
]);
export type QueryResponse = z.infer<typeof queryResponseSchema>;

export const sourceRangeSchema = z
  .strictObject({
    start: z.number().int().nonnegative(),
    end: z.number().int().nonnegative(),
  })
  .refine((range) => range.end >= range.start, { message: "Source range end must not precede its start." });
export type SourceRange = z.infer<typeof sourceRangeSchema>;

export const diagnosticSchema = z.strictObject({
  severity: z.enum(["error", "warning", "info", "hint"]),
  code: z.string().min(1),
  message: z.string(),
  range: sourceRangeSchema.optional(),
});
export type Diagnostic = z.infer<typeof diagnosticSchema>;

export const runtimeScalarSchema = z.discriminatedUnion("type", [
  z.strictObject({ type: z.literal("nil") }),
  z.strictObject({ type: z.literal("bool"), value: z.boolean() }),
  z.strictObject({ type: z.literal("int"), value: z.string() }),
  z.strictObject({ type: z.literal("float"), value: z.number().finite() }),
  z.strictObject({
    type: z.literal("string"),
    value: z.string(),
    truncated: z.boolean(),
  }),
  z.strictObject({ type: z.literal("symbol"), value: z.string() }),
]);
export type RuntimeScalar = z.infer<typeof runtimeScalarSchema>;

export const runtimeValueTruncationReasonSchema = z.enum([
  "depthLimit",
  "objectLimit",
  "slotLimit",
  "stringLimit",
  "byteLimit",
  "unsupportedRuntimeKind",
]);
export type RuntimeValueTruncationReason = z.infer<typeof runtimeValueTruncationReasonSchema>;

export const runtimeValueSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("scalar"), scalar: runtimeScalarSchema }),
  z.strictObject({
    kind: z.literal("reference"),
    runtimeIdentityKey: runtimeIdentityKeySchema,
    classRuntimeIdentityKey: runtimeIdentityKeySchema,
    displayName: z.string().optional(),
  }),
  z.strictObject({
    kind: z.literal("truncated"),
    reason: runtimeValueTruncationReasonSchema,
  }),
]);
export type RuntimeValue = z.infer<typeof runtimeValueSchema>;

export const cellResultSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("unit") }),
  z.strictObject({ kind: z.literal("value"), value: runtimeValueSchema }),
]);
export type CellResult = z.infer<typeof cellResultSchema>;

export const evaluateCellRequestSchema = z.strictObject({
  requestId: z.string().uuid(),
  expectedRuntimeVersion: runtimeVersionSchema,
  source: z.string(),
});
export type EvaluateCellRequest = z.infer<typeof evaluateCellRequestSchema>;

export const cellResponseSchema = z.discriminatedUnion("outcome", [
  z.strictObject({
    outcome: z.literal("succeeded"),
    runtimeVersion: runtimeVersionSchema,
    result: cellResultSchema,
    diagnostics: z.array(diagnosticSchema),
  }),
  z.strictObject({
    outcome: z.literal("failed"),
    runtimeVersion: runtimeVersionSchema,
    diagnostics: z.array(diagnosticSchema),
  }),
  z.strictObject({
    outcome: z.literal("cancelled"),
    runtimeVersion: runtimeVersionSchema,
    diagnostics: z.array(diagnosticSchema),
  }),
  z.strictObject({
    outcome: z.literal("budgetExceeded"),
    runtimeVersion: runtimeVersionSchema,
    diagnostics: z.array(diagnosticSchema),
  }),
]);
export type CellResponse = z.infer<typeof cellResponseSchema>;

export const runtimeClassSchema = z.strictObject({
  runtimeIdentityKey: runtimeIdentityKeySchema,
  declarationIdentityKey: declarationIdentityKeySchema.optional(),
  displayName: z.string(),
  metaclassRuntimeIdentityKey: runtimeIdentityKeySchema,
  superclassRuntimeIdentityKey: runtimeIdentityKeySchema.nullable().optional(),
});
export type RuntimeClass = z.infer<typeof runtimeClassSchema>;

export const runtimeSlotValueSchema = runtimeValueSchema;
export type RuntimeSlotValue = RuntimeValue;

/** The host publishes own data slots only; browsing never invokes getters or methods. */
export const runtimeOwnDataSlotSchema = z.strictObject({
  name: z.string().min(1),
  memberIdentityKey: memberIdentityKeySchema.optional(),
  value: runtimeValueSchema,
});
export type RuntimeOwnDataSlot = z.infer<typeof runtimeOwnDataSlotSchema>;

export const runtimeObjectSchema = z.strictObject({
  runtimeIdentityKey: runtimeIdentityKeySchema,
  classRuntimeIdentityKey: runtimeIdentityKeySchema,
  displayName: z.string().optional(),
  ownDataSlots: z.array(runtimeOwnDataSlotSchema),
});
export type RuntimeObject = z.infer<typeof runtimeObjectSchema>;

export const runtimeTruncationSchema = z.strictObject({
  objectLimitReached: z.boolean(),
  slotLimitReached: z.boolean(),
  depthLimitReached: z.boolean(),
  byteLimitReached: z.boolean(),
});
export type RuntimeTruncation = z.infer<typeof runtimeTruncationSchema>;

export const runtimeSnapshotSchema = z.strictObject({
  runtimeVersion: runtimeVersionSchema,
  loadedClasses: z.array(runtimeClassSchema),
  objects: z.array(runtimeObjectSchema),
  truncation: runtimeTruncationSchema,
});
export type RuntimeSnapshot = z.infer<typeof runtimeSnapshotSchema>;

export const apiErrorCodeSchema = z.enum([
  "invalidRequest",
  "staleCatalog",
  "staleSnapshot",
  "staleRuntime",
  "requestIdConflict",
  "unknownSession",
  "resourceLimit",
  "hostUnavailable",
  "forbiddenOrigin",
  "invalidHost",
  "internal",
]);
export type ApiErrorCode = z.infer<typeof apiErrorCodeSchema>;

export const apiErrorBodySchema = z.strictObject({
  error: z.strictObject({
    code: apiErrorCodeSchema,
    message: z.string(),
    currentSnapshotVersion: snapshotVersionSchema.optional(),
    currentRuntimeVersion: runtimeVersionSchema.optional(),
  }),
});
export type ApiErrorBody = z.infer<typeof apiErrorBodySchema>;

export interface SystemApiRequestOptions {
  signal?: AbortSignal;
}

export interface SystemApi {
  getEnvironments(options?: SystemApiRequestOptions): Promise<EnvironmentCatalog>;
  createSession(
    request: CreateSessionRequest,
    options?: SystemApiRequestOptions,
  ): Promise<SystemSession>;
  getBrowser(sessionId: SessionId, options?: SystemApiRequestOptions): Promise<BrowserSnapshot>;
  query(
    sessionId: SessionId,
    request: SystemQuery,
    options?: SystemApiRequestOptions,
  ): Promise<QueryResponse>;
  evaluateCell(
    sessionId: SessionId,
    request: EvaluateCellRequest,
    options?: SystemApiRequestOptions,
  ): Promise<CellResponse>;
  getRuntime(sessionId: SessionId, options?: SystemApiRequestOptions): Promise<RuntimeSnapshot>;
  closeSession(sessionId: SessionId, options?: SystemApiRequestOptions): Promise<void>;
}

export type SystemApiErrorKind = "notFound" | "http" | "connection" | "cancelled" | "protocol";

export class SystemApiHttpError extends Error {
  readonly kind: "notFound" | "http";

  constructor(
    readonly status: number,
    readonly body?: ApiErrorBody,
    readonly responseText?: string,
    readonly responseError?: unknown,
  ) {
    super(`System API request failed with HTTP ${status}.`);
    this.name = "SystemApiHttpError";
    this.kind = status === 404 ? "notFound" : "http";
  }
}

export class SystemApiConnectionError extends Error {
  readonly kind = "connection" as const;

  constructor(message: string, readonly cause?: unknown) {
    super(message);
    this.name = "SystemApiConnectionError";
  }
}

export class SystemApiCancelledError extends Error {
  readonly kind = "cancelled" as const;

  constructor(readonly cause?: unknown) {
    super("The System API request was cancelled.");
    this.name = "SystemApiCancelledError";
  }
}

export class SystemApiProtocolError extends Error {
  readonly kind = "protocol" as const;

  constructor(
    message: string,
    readonly path: string,
    readonly status?: number,
    readonly cause?: unknown,
  ) {
    super(message);
    this.name = "SystemApiProtocolError";
  }
}

type ResponseSchema<T> = z.ZodType<T>;

function isAbortError(error: unknown): boolean {
  return typeof error === "object" && error !== null && "name" in error && error.name === "AbortError";
}

function isJsonMediaType(contentType: string | null): boolean {
  if (contentType === null) return false;
  const mediaType = contentType.split(";", 1)[0]?.trim().toLowerCase();
  return mediaType === "application/json" || (mediaType?.startsWith("application/") === true && mediaType.endsWith("+json"));
}

function parseJsonText(text: string, path: string, status?: number): JsonValue {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (cause) {
    throw new SystemApiProtocolError("System API returned invalid JSON.", path, status, cause);
  }

  const parsed = jsonValueSchema.safeParse(value);
  if (!parsed.success) {
    throw new SystemApiProtocolError("System API returned a value that is not valid JSON data.", path, status, parsed.error);
  }
  return parsed.data;
}

function parseResponse<T>(schema: ResponseSchema<T>, value: JsonValue, path: string, status: number): T {
  const result = schema.safeParse(value);
  if (!result.success) {
    throw new SystemApiProtocolError(
      "System API response did not match the versioned contract.",
      path,
      status,
      result.error,
    );
  }
  return result.data;
}

function encodeSessionId(sessionId: SessionId): string {
  return encodeURIComponent(sessionIdSchema.parse(sessionId));
}

export class FetchSystemApi implements SystemApi {
  constructor(private readonly fetcher: typeof fetch = globalThis.fetch.bind(globalThis)) {}

  getEnvironments(options?: SystemApiRequestOptions): Promise<EnvironmentCatalog> {
    return this.requestJson("environments", environmentCatalogSchema, { method: "GET" }, options);
  }

  createSession(
    request: CreateSessionRequest,
    options?: SystemApiRequestOptions,
  ): Promise<SystemSession> {
    const body = createSessionRequestSchema.parse(request);
    return this.requestJson("sessions", systemSessionSchema, this.post(body), options);
  }

  getBrowser(sessionId: SessionId, options?: SystemApiRequestOptions): Promise<BrowserSnapshot> {
    return this.requestJson(
      `sessions/${encodeSessionId(sessionId)}/browser`,
      browserSnapshotSchema,
      { method: "GET" },
      options,
    );
  }

  query(
    sessionId: SessionId,
    request: SystemQuery,
    options?: SystemApiRequestOptions,
  ): Promise<QueryResponse> {
    const body = queryRequestSchema.parse(request);
    return this.requestJson(
      `sessions/${encodeSessionId(sessionId)}/queries`,
      queryResponseSchema,
      this.post(body),
      options,
    );
  }

  evaluateCell(
    sessionId: SessionId,
    request: EvaluateCellRequest,
    options?: SystemApiRequestOptions,
  ): Promise<CellResponse> {
    const body = evaluateCellRequestSchema.parse(request);
    return this.requestJson(
      `sessions/${encodeSessionId(sessionId)}/cells`,
      cellResponseSchema,
      this.post(body),
      options,
    );
  }

  getRuntime(sessionId: SessionId, options?: SystemApiRequestOptions): Promise<RuntimeSnapshot> {
    return this.requestJson(
      `sessions/${encodeSessionId(sessionId)}/runtime`,
      runtimeSnapshotSchema,
      { method: "GET" },
      options,
    );
  }

  async closeSession(sessionId: SessionId, options?: SystemApiRequestOptions): Promise<void> {
    const path = `sessions/${encodeSessionId(sessionId)}`;
    const response = await this.send(path, { method: "DELETE" }, options);
    if (!response.ok) throw await this.httpError(response, path);

    const text = await this.readText(response, path);
    if (text.trim() === "") return;

    const body = parseJsonText(text, path, response.status);
    if (!isJsonMediaType(response.headers.get("content-type"))) {
      throw new SystemApiProtocolError(
        "System API returned JSON with a non-JSON content type.",
        path,
        response.status,
      );
    }
    apiErrorBodySchema.parse(body);
  }

  private post(body: unknown): RequestInit {
    return {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    };
  }

  private async requestJson<T>(
    route: string,
    schema: ResponseSchema<T>,
    init: RequestInit,
    options?: SystemApiRequestOptions,
  ): Promise<T> {
    const path = `${SYSTEM_API_BASE_PATH}${route}`;
    const response = await this.send(route, init, options);
    if (!response.ok) throw await this.httpError(response, path);

    const text = await this.readText(response, path);
    if (text.trim() === "") {
      throw new SystemApiProtocolError("System API returned an empty JSON response.", path, response.status);
    }

    const value = parseJsonText(text, path, response.status);
    if (!isJsonMediaType(response.headers.get("content-type"))) {
      throw new SystemApiProtocolError(
        "System API returned JSON with a non-JSON content type.",
        path,
        response.status,
      );
    }
    return parseResponse(schema, value, path, response.status);
  }

  private async send(
    route: string,
    init: RequestInit,
    options?: SystemApiRequestOptions,
  ): Promise<Response> {
    const headers = new Headers(init.headers);
    headers.set("Accept", "application/json");
    if (init.method === "POST") headers.set("Content-Type", "application/json");

    const origin = globalThis.location?.origin;
    if (!origin) {
      throw new SystemApiConnectionError("The System API requires a browser page with a local origin.");
    }
    const url = new URL(`${SYSTEM_API_BASE_PATH}${route}`, origin);

    try {
      return await this.fetcher(url.toString(), {
        ...init,
        headers,
        mode: "same-origin",
        credentials: "same-origin",
        cache: "no-store",
        signal: options?.signal,
      });
    } catch (cause) {
      if (options?.signal?.aborted || isAbortError(cause)) throw new SystemApiCancelledError(cause);
      throw new SystemApiConnectionError("Could not connect to the local Telos system host.", cause);
    }
  }

  private async readText(response: Response, path: string): Promise<string> {
    try {
      return await response.text();
    } catch (cause) {
      throw new SystemApiConnectionError(`Could not read the System API response from ${path}.`, cause);
    }
  }

  private async httpError(response: Response, path: string): Promise<SystemApiHttpError> {
    let text: string;
    try {
      text = await response.text();
    } catch (responseError) {
      return new SystemApiHttpError(response.status, undefined, undefined, responseError);
    }
    if (text.trim() === "") return new SystemApiHttpError(response.status);

    try {
      const body = parseJsonText(text, path, response.status);
      if (!isJsonMediaType(response.headers.get("content-type"))) {
        const responseError = new SystemApiProtocolError(
          "System API returned JSON with a non-JSON content type.",
          path,
          response.status,
        );
        return new SystemApiHttpError(response.status, undefined, text, responseError);
      }
      return new SystemApiHttpError(response.status, apiErrorBodySchema.parse(body));
    } catch (responseError) {
      return new SystemApiHttpError(response.status, undefined, text, responseError);
    }
  }
}

/** Singleton bound to the current page origin; callers cannot configure a remote host URL. */
export const systemApi: SystemApi = new FetchSystemApi();
