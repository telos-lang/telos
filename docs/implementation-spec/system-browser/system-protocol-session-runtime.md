# CLIT003.C2 — System Protocol, Session, Runtime, and Security Specification

---
id: CLIT003.C2.PROTOCOL
category: CLIT
program: CLIT003
checkpoint: CLIT003.C2
kind: protocol-and-runtime-specification
document_status: PROPOSED
baseline: 5709f8183ee071c0a2b71e6e1ee3ad7e6d60bb9b
---

# CLIT003.C2 — System Protocol and Runtime Contract

## 1. Scope

This specification defines the concrete browser/host protocol for C2.

The C1 Zod schemas are the starting point, but several coordinated amendments are required before the host is implemented because the current contract cannot faithfully represent artifact-product discovery, retry-safe stateful evaluation or lossless runtime scalar values.

No server implementation should hard-code the known defects and then require a second protocol migration immediately afterward.

## 2. Protocol version

The route namespace remains:

```text
/_telos/system/v1/
```

The amendments in this specification are still the first operational host contract because C1 never had a live producer.

No compatibility decoder for an unimplemented host protocol is required.

The TypeScript schema and Rust DTOs must change atomically.

## 3. Required wire amendments

The following contract changes are required before C2 host implementation.

| Current shape | C2 shape | Reason |
|---|---|---|
| `packageIdentityKeys: PackageIdentityKey[]` | `rootPackageIdentityKey: PackageIdentityKey` | one canonical compiler root is currently established |
| `SystemSession` omits versions | session returns `snapshotVersion` and `runtimeVersion` | later requests need explicit session epochs |
| artifact-product query accepts opaque product key but no endpoint publishes keys | browser snapshot publishes artifact-product catalog | opaque keys must be discoverable |
| query request carries no snapshot precondition | add `expectedSnapshotVersion` | prevents future/static-world races and defines stale behavior |
| cell request is `{ source }` | add `requestId` and `expectedRuntimeVersion` | prevents accidental duplicate stateful execution |
| successful cell returns arbitrary JSON | return a typed bounded runtime value | browser must not execute `toString` or lose scalar fidelity |
| runtime scalar is plain JS scalar | typed scalar payload | Telos integers/symbols/nil cannot always be represented faithfully as JS number/string |
| runtime truncation is implicit | explicit truncation state | omitted runtime objects must not look like complete inspection |
| API errors accept arbitrary JSON | structured error envelope | clients need deterministic stale/limit/security behavior |

## 4. Proposed session contract

Conceptually:

```ts
const createSessionRequestSchema = z.strictObject({
  environmentId: environmentIdSchema,
  rootPackageIdentityKey: packageIdentityKeySchema,
});

const systemSessionSchema = z.strictObject({
  sessionId: sessionIdSchema,
  environmentId: environmentIdSchema,
  rootPackageIdentityKey: packageIdentityKeySchema,
  snapshotVersion: snapshotVersionSchema,
  runtimeVersion: runtimeVersionSchema,
});
```

The host validates that the package key belongs to the supplied environment/catalog generation and computes its closure itself.

## 5. Artifact product catalog

Add a browser-visible catalog:

```ts
const browserArtifactProductSchema = z.strictObject({
  identityKey: artifactProductIdentityKeySchema,
  packageIdentityKey: packageIdentityKeySchema,
  kind: z.enum([
    "semanticWorld",
    "presentation",
    "queryImage",
    "moduleWorld",
    "executable",
  ]),
  label: z.string().min(1),
});
```

Only products actually supported for bounded inspection are advertised.

The exact supported `kind` set may be narrower than the example above after inspection of the current artifact container.

`BrowserSnapshot` gains:

```ts
artifactProducts: z.array(browserArtifactProductSchema)
```

A caller never types or fabricates an artifact-product key.

## 6. Static query precondition

A query request carries the static world it expects:

```ts
const queryRequestSchema = z.strictObject({
  expectedSnapshotVersion: snapshotVersionSchema,
  query: systemQueryBodySchema,
});
```

If the session's current static version differs, return HTTP `409` with the current version.

C2 v1 does not mutate the static world, so this should not occur during normal operation. The precondition makes future reload behavior unambiguous.

## 7. Runtime scalar representation

Plain JSON numbers are insufficient for a language runtime because not every Telos integer can safely be represented as an IEEE-754 JavaScript number.

Use a typed scalar:

```ts
const runtimeScalarSchema = z.discriminatedUnion("type", [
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
```

The decimal string for `int` is data representation, not display dispatch.

The exact scalar set must match the live `Value` representation. Unsupported immediate/native values degrade to reference or truncated representation rather than being coerced to a misleading scalar.

## 8. Runtime value representation

Use one shared bounded value contract for cell results and object slots:

```ts
const runtimeValueSchema = z.discriminatedUnion("kind", [
  z.strictObject({
    kind: z.literal("scalar"),
    scalar: runtimeScalarSchema,
  }),
  z.strictObject({
    kind: z.literal("reference"),
    runtimeIdentityKey: runtimeIdentityKeySchema,
    classRuntimeIdentityKey: runtimeIdentityKeySchema,
    displayName: z.string().optional(),
  }),
  z.strictObject({
    kind: z.literal("truncated"),
    reason: z.enum([
      "depthLimit",
      "objectLimit",
      "slotLimit",
      "stringLimit",
      "unsupportedRuntimeKind",
    ]),
  }),
]);
```

`displayName` is always produced without invoking user code.

## 9. Cell request identity and precondition

Cell requests become:

```ts
const evaluateCellRequestSchema = z.strictObject({
  requestId: z.string().uuid(),
  expectedRuntimeVersion: runtimeVersionSchema,
  source: z.string(),
});
```

`requestId` has session scope.

The host retains a bounded cache of recent completed cell requests.

The rules are:

```text
new requestId + current runtime version
    → execute exactly once

same requestId + identical source/precondition
    → return cached response, do not execute

same requestId + different payload
    → HTTP 409 protocol conflict

new requestId + stale runtime version
    → HTTP 409, do not execute
```

A browser network timeout therefore does not force the user to guess whether retrying will duplicate a mutation.

## 10. Cell result

Successful cells distinguish statement completion from an expression result:

```ts
const cellSuccessValueSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("unit") }),
  z.strictObject({
    kind: z.literal("value"),
    value: runtimeValueSchema,
  }),
]);
```

The response remains outcome-tagged:

```ts
{
  outcome: "succeeded",
  runtimeVersion,
  result,
  diagnostics
}

{
  outcome: "failed" | "cancelled" | "budgetExceeded",
  runtimeVersion,
  diagnostics
}
```

A result object is never converted through `toString`.

## 11. Structured diagnostics

The browser diagnostic minimum remains:

```text
severity
code
message
optional source range
```

The interactive evaluator must produce these facts directly from typed parser/compiler/runtime diagnostics.

Existing pure diagnostic presenters may still be used by the terminal REPL.

The System host must not parse terminal-rendered output to recover codes or ranges.

If runtime diagnostics currently lack a typed code/range required by the browser, fix the typed diagnostic transport at its owner before implementing the HTTP mapping.

## 12. Runtime version semantics

`runtimeVersion` is a session operation epoch.

Initial runtime state is:

```text
R0
```

For each new cell request that passes session/request-id/version admission and is accepted by the runtime worker:

```text
current Rn
    ↓ execute one admitted operation
response carries R(n+1)
session becomes R(n+1)
```

This increment happens regardless of `succeeded`, `failed`, `cancelled` or `budgetExceeded`.

The reason is conservative correctness: dependency processing, initialization or guest execution may have produced side effects before failure.

A duplicate `requestId` returns its previously recorded version and does not increment again.

A request rejected before execution admission does not increment.

`GET runtime` never increments the version.

## 13. Runtime root set

`GET sessions/{id}/runtime` exposes a bounded root-reachable graph.

The root set is:

```text
interactive module global values
globals of package modules actually loaded/initialized in this session
retained cell-result references required by the interactive workspace
```

Static package declarations that have never been loaded do not become runtime objects merely because they exist in `BrowserSnapshot`.

Compiler-internal and VM-bookkeeping roots are not automatically exposed.

## 14. Traversal algorithm

Traversal is deterministic breadth-first traversal over approved raw storage references.

Conceptually:

```text
ordered roots
    ↓
assign/reuse RuntimeIdentityKey
    ↓
inspect object's concrete raw storage
    ↓
emit own public data slots
    ↓
enqueue referenced values
    ↓
stop at configured bounds
```

Ordering must be stable for the same VM state:

```text
roots by stable module/session order
globals by declared slot/name order
objects by first discovery
instance slots by layout order
```

No traversal step performs dynamic dispatch.

## 15. Own data slots

For an ordinary instance the browser exposes its actual own storage slots.

Inherited layout may physically contribute slots to an instance, but the DTO must label a slot using the canonical field that owns that storage location where such identity exists.

Computed properties are not slots.

Getters and setters are not invoked.

Class-side/static storage is outside the initial `RuntimeObject.ownDataSlots` contract unless a canonical raw-storage projection is separately specified.

## 16. Loaded classes

`loadedClasses` means runtime classes currently materialized by the session VM.

It does not mean every class declaration in `BrowserSnapshot`.

The host publishes:

```text
runtime class identity
display name from raw class metadata
metaclass runtime identity
runtime superclass identity
optional canonical static declaration identity
```

If current public VM APIs cannot enumerate loaded classes without heap-wide private access, introduce a narrow read-only class iterator at `telos-core`; do not expose generic heap enumeration.

## 17. Runtime display names

Display names are non-semantic labels.

They may come from:

```text
raw class metadata
canonical static declaration label
native primitive kind
host-generated reference label
```

They must never come from:

```text
toString
getter invocation
custom formatting method
user serialization hook
```

## 18. Runtime graph truncation

The runtime response must state whether it is complete under the host's traversal policy.

Recommended addition:

```ts
const runtimeTruncationSchema = z.strictObject({
  objectLimitReached: z.boolean(),
  slotLimitReached: z.boolean(),
  depthLimitReached: z.boolean(),
  byteLimitReached: z.boolean(),
});

const runtimeSnapshotSchema = z.strictObject({
  runtimeVersion: runtimeVersionSchema,
  loadedClasses: z.array(runtimeClassSchema),
  objects: z.array(runtimeObjectSchema),
  truncation: runtimeTruncationSchema,
});
```

Silently omitting objects would make a partial snapshot indistinguishable from a complete one.

## 19. Initial runtime inspection limits

Defaults are host policy and must be configurable, but C2 should begin with deliberately finite values.

A reasonable starting profile for measurement is:

| Limit | Initial planning value |
|---|---:|
| runtime objects returned | 2,048 |
| total slots returned | 16,384 |
| traversal depth | 32 |
| one string scalar | 16 KiB |
| serialized runtime snapshot | 8 MiB |
| cell source | 64 KiB |
| recent idempotency records/session | 256 |
| active sessions | 4 |

These are planning defaults, not language semantics. Acceptance measurements may justify changing them.

## 20. Cell execution control

The VM must expose an embedding-oriented execution control object.

Conceptually:

```rust
pub struct ExecutionControl {
    pub fuel: u64,
    pub cancellation: CancellationToken,
    pub deadline: Option<Instant>,
    pub allocation_budget: RuntimeAllocationBudget,
}
```

Exact representation is not prescribed.

Fuel/cancellation must be polled at VM safe points including bytecode dispatch and any long-running native operation that can perform unbounded guest-visible work.

A deadline does not kill the thread. It causes the cooperative control state to become terminal.

Allocation accounting must cover aggregate session growth sufficiently to prevent a cell from exhausting the host process through repeated individually legal allocations.

## 21. Cancellation

HTTP disconnection alone does not automatically mean guest cancellation, because the browser may reconnect using `requestId`.

Explicit cancellation can initially be driven by server deadline/resource policy.

If a later UI adds a Cancel action, it should address the current `requestId` and trigger the worker's cancellation token.

The resulting cell response remains cached for idempotent retry.

## 22. Session concurrency

A session has one runtime execution lane.

The following may overlap:

```text
GET browser
static semantic queries
artifact inspection
```

The following are serialized against one VM:

```text
cell evaluation
runtime snapshot capture
session close
```

`GET runtime` waits for an executing cell rather than inspecting a mutating VM concurrently.

A second cell request may queue behind the first or be rejected with a specific busy status; the chosen behavior must be deterministic. For C2, bounded FIFO serialization is preferred.

## 23. Session expiration

Sessions have explicit close and idle expiry.

Idle expiry occurs only when no runtime command is active.

Expiration must release:

```text
VM
worker thread
runtime identity tables
request-id cache
artifact/session handles
static session projection
```

Browser disappearance is not reliable lifecycle signaling and must not be the only cleanup mechanism.

## 24. HTTP route semantics

| Route | Success | Important failures |
|---|---|---|
| `GET environments` | current catalog generation | 403 security rejection, 500 host failure |
| `POST sessions` | new immutable/static + cold runtime session | 400 malformed, 409 stale catalog, 429 session limit, 422 invalid root |
| `GET sessions/{id}/browser` | current Browser snapshot | 404 unknown/expired session |
| `POST sessions/{id}/queries` | tagged semantic/product outcome | 404 session, 409 snapshot mismatch, 400 invalid key/query |
| `POST sessions/{id}/cells` | tagged cell outcome | 404 session, 409 stale runtime/request-id conflict, 413 source too large, 429 queue/resource limit |
| `GET sessions/{id}/runtime` | bounded runtime snapshot | 404 session, 503 runtime unavailable/faulted |
| `DELETE sessions/{id}` | 204 or agreed empty JSON | 404 optional/idempotent policy, 409 if close policy requires |

Semantic `unknown` is not represented by HTTP failure.

## 25. Structured API errors

Use a stable envelope:

```ts
const apiErrorSchema = z.strictObject({
  error: z.strictObject({
    code: z.enum([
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
    ]),
    message: z.string(),
    currentSnapshotVersion: snapshotVersionSchema.optional(),
    currentRuntimeVersion: runtimeVersionSchema.optional(),
  }),
});
```

The message is presentation text. The code carries machine meaning.

## 26. Listener model

Production live mode binds by default to:

```text
127.0.0.1:<ephemeral-port>
```

The browser is opened using that exact origin.

Do not bind to `0.0.0.0`.

A fixed port may be allowed only as an explicit command-line option.

The host logs the exact URL and does not accept alternate Host authorities merely because they resolve to loopback.

## 27. Same-origin serving

Production:

```text
GET /
    → built apps/telos-system asset

GET /assets/...
    → immutable frontend asset

/_telos/system/v1/...
    → API
```

API matching occurs before SPA/static fallback.

Unknown API paths return API `404`; they must never return `index.html`.

The production host must not invoke Vite or Node.

## 28. Development serving

Development may use:

```text
browser
  → 127.0.0.1:3001 Vite
  → proxy /_telos/system/v1/*
  → Archon System host
```

The backend must enable the development origin only under an explicit development option.

Wildcard CORS is prohibited.

## 29. Host and Origin validation

Every request validates `Host` against the exact authority printed/opened by the host.

Mutating API requests require exact `Origin`.

Browser API requests should additionally require an expected fetch context such as `Sec-Fetch-Site: same-origin` where supported.

Requests with a foreign `Origin`, hostile `Host`, or DNS-rebinding-style mismatch are rejected before session lookup.

## 30. Browser-bound host credential

Session IDs are locators, not authorization.

The host establishes a random process-local browser credential when serving the app.

A practical implementation is an HTTP-only host cookie with:

```text
SameSite=Strict
host-only scope
API path scope
high entropy
process lifetime
```

Every API route requires the credential.

Mutating operations additionally require exact same-origin validation and JSON request semantics.

The host credential is not a Telos capability and is not exposed to guest code.

## 31. CORS and request content

The host sends no permissive CORS policy.

POST operations require:

```text
Content-Type: application/json
```

Request body size is bounded before JSON parsing.

Unsupported content types are rejected.

## 32. Static asset security

Static serving must use a fixed configured frontend root.

The server must reject:

```text
path traversal
encoded traversal
backslash traversal
NUL/control paths
directory listing
symlink escape where relevant to the serving implementation
```

Prefer a maintained static-serving implementation with its own canonical path handling.

## 33. Browser security headers

At minimum the app response should establish a restrictive CSP appropriate for the built frontend and prevent MIME sniffing.

Production should not permit arbitrary remote script execution inside the System origin.

The exact CSP is finalized against the generated Vite assets during implementation.

## 34. Faulted runtime sessions

A fatal VM/runtime host fault transitions the runtime lane to a faulted state.

The static browser world may remain immutable and valid, but further cell/runtime operations return a clear unavailable/faulted response.

Do not silently create a replacement VM because that would erase session state while preserving the same runtime identity/version namespace.

The user may close the session and create a new one.

## 35. Security acceptance

Security acceptance requires hostile-request tests, not source review alone.

The test matrix must include:

```text
foreign Origin
malicious Host
DNS-rebinding Host mismatch
missing browser credential
cross-origin form-style request
wrong Content-Type
oversized JSON body
encoded static traversal
stale session ID
stale runtime version
duplicate request ID
session-limit exhaustion
nonterminating guest cell
allocation-heavy guest cell
```

A local-only service that executes code is still a security boundary.