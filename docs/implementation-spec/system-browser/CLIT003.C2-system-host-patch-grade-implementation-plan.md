---
id: CLIT003.C2.P1
category: CLIT
program: CLIT003
checkpoint: CLIT003.C2
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
repository: telos-lang/telos
branch: next
audited_revision: af597a4b2e76df61a4277a35c28fec6760972733
audited_at: 2026-11-14
---

# CLIT003.C2 — Telos System Host Backend
## Patch-grade implementation plan against current `next`

> **Repository baseline:** `next` at `af597a4b2e76df61a4277a35c28fec6760972733`  
> **Rust toolchain:** `nightly-2026-07-10` from `rust-toolchain.toml`  
> **Frontend:** `apps/telos-system`  
> **Host owner:** `archon`  
> **Static semantic authority:** `telos-semantic` / `PackageCompilerImage`  
> **Live runtime authority:** `telos-core::vm::VM`  
> **Current checkpoint:** `CLIT003.C2` remains deferred until implementation is explicitly authorized.

This document is an implementation plan, not an architectural sketch. It is written against the repository state above and names the current files, symbols, ownership boundaries, API gaps, concrete changes, tests, and acceptance gates required to implement the Telos System Browser backend.

Line numbers below are observational anchors at the audited revision. **Symbols and file paths are authoritative; line numbers are navigation hints and must be re-grepped before editing if `next` moves.**

---

# 1. Objective

Implement a real local backend for `apps/telos-system` that allows a user to:

1. discover a host-validated package environment;
2. create one explicit System session rooted at one selected package;
3. browse package/module/declaration/member/compiler relations without executing package initializers;
4. run bounded semantic and artifact-product queries against the session's immutable compiler snapshot;
5. execute Telos cells only on explicit user action in a persistent runtime session;
6. inspect live classes and objects from the current VM without invoking getters, methods, `toString`, serializers, or user reflection hooks;
7. close or expire the session and reclaim all retained compiler/runtime state;
8. do all of the above through a loopback-only, same-origin, versioned HTTP service.

The implementation **must not create a second semantic model in Archon**. Archon coordinates package authority, HTTP/session lifecycle, opaque host identities, resource policy, and DTO projection. Static meaning remains owned by compiler-published semantic products. Runtime facts remain owned by the selected VM.

The intended runtime command is:

```text
archon system
```

The intended HTTP route base remains:

```text
/_telos/system/v1/
```

---

# 2. Non-negotiable requirements

The implementation must preserve the following requirements. Treat these as acceptance invariants, not suggestions.

| ID | Requirement |
|---|---|
| `SYS-R01` | `archon` owns project/workspace discovery, package selection, dependency closure, toolchain selection, and host lifetime. `telos-cli` does not become the System host owner. |
| `SYS-R02` | The browser submits only host-issued package identity keys. It never submits arbitrary filesystem paths as package authority and never computes dependency closure. |
| `SYS-R03` | C2 v1 has **one selected root package**. The host computes its normal/production dependency closure with `ResolvedPackageGraph::production_closure`. Do not concatenate unrelated semantic snapshots to simulate a multi-root world. |
| `SYS-R04` | Static browsing uses `PackageCompilerImage`, `SemanticSnapshot`, validated artifact products, and compiler-owned API presentation. It does not initialize source modules or execute user code. |
| `SYS-R05` | `snapshotVersion` identifies the immutable static session world. Cell execution does not change it. |
| `SYS-R06` | `runtimeVersion` identifies the mutable runtime operation epoch. Every newly admitted cell attempt advances it once, including failed/cancelled/budget-exceeded attempts, because guest-visible side effects may precede the terminal outcome. |
| `SYS-R07` | Every state-changing cell request is idempotency-addressed by a client `requestId` and guarded by `expectedRuntimeVersion`. A transport retry must not execute the cell twice. |
| `SYS-R08` | Semantic query requests are guarded by `expectedSnapshotVersion`. A stale request is a protocol conflict, not a semantic `unknown`. |
| `SYS-R09` | Static identity keys and runtime identity keys are separate host namespaces. No `ObjRef`, `ClassId`, `TypeId`, arena index, pointer, slot index, or process-local compiler ID is exposed as a wire identity. |
| `SYS-R10` | Browser relation kinds remain distinct: class inheritance, metaclass inheritance, metaclass-of, instance-of, proper subtype, trait conformance, trait refinement, trait requirement, trait implementation, member override, containment. One relation must never be inferred from another in the HTTP adapter. |
| `SYS-R11` | Static semantic query outcomes preserve epistemic state. `Refuted`/known-false is different from `Blocked`, `DynamicBoundary`, `Cancelled`, `BudgetExceeded`, unavailable data, and internal failure. |
| `SYS-R12` | Passive runtime inspection is raw, bounded, and non-dispatching. It must not call getters, methods, `toString`, custom iteration, serialization, or reflection hooks. |
| `SYS-R13` | Runtime inspection is root-reachable from approved session roots. It is **not** `Heap::iter_objects()` over the entire heap. |
| `SYS-R14` | A runtime class is joined to a static declaration only through canonical runtime resolution such as `VM::resolve_declaration_class(&DeclarationId)`, never by display-name matching. |
| `SYS-R15` | A mutable VM is owned by exactly one session runtime worker. Cell execution, runtime snapshot capture, and close are serialized through that worker. Static snapshot queries may run concurrently. |
| `SYS-R16` | Arbitrary browser-executed guest code is not enabled until the VM has cooperative fuel/deadline/cancellation and aggregate allocation control sufficient to terminate an infinite or allocation-heavy cell without abandoning a live Rust thread. |
| `SYS-R17` | The production host binds to loopback only, validates exact `Host` and mutation `Origin`, uses no wildcard CORS, bounds request bodies, protects the host with a process-local browser credential, and routes API paths before SPA fallback. |
| `SYS-R18` | Production serving does not require Node/Vite. Development may use Vite at `127.0.0.1:3001` with an explicit proxy to the local host. |
| `SYS-R19` | The host never parses rendered compiler/REPL diagnostics to recover semantic data. Structured diagnostics must be transported from their typed owner. |
| `SYS-R20` | C2 is not complete because routes compile. Completion requires real package browsing, persistent bounded cells, non-dispatching runtime inspection, hostile-request security tests, and end-to-end browser verification. |

---

# 3. Current repository state and exact implementation seams

## 3.1 Existing System frontend contract

File:

```text
apps/telos-system/src/lib/system-api.ts
```

Important current symbols at the audited revision:

| Symbol | Approx. line | Current state |
|---|---:|---|
| `createSessionRequestSchema` | 78 | accepts `packageIdentityKeys: PackageIdentityKey[]` |
| `systemSessionSchema` | 84 | returns package key array but no static/runtime versions |
| `browserSnapshotSchema` | 315 | packages/modules/declarations/members/relations; no artifact-product catalog |
| `artifactProductQuerySchema` | 371 | requires an opaque product key that the host currently has no way to publish |
| `queryRequestSchema` | 378 | carries no `expectedSnapshotVersion` |
| `queryResponseSchema` | ~420 | already preserves tagged known/unknown/unavailable/blocked/cancelled/budgetExceeded |
| `evaluateCellRequestSchema` | 475 | currently `{ source }` only |
| `cellResponseSchema` | 478 | success result is arbitrary JSON |
| `runtimeSlotValueSchema` | 512 | scalar uses JS string/finite-number/bool/null |
| `runtimeSnapshotSchema` | 543 | no explicit truncation/census state |
| `FetchSystemApi` | 671 | same-origin fetch client; correct base for live integration |

File:

```text
apps/telos-system/src/app.tsx
```

Current behavior that must change:

- around line 119, `selectedPackageKeys` is an array and the UI supports multi-selection;
- `createSession` around line 239 sends `packageIdentityKeys`;
- artifact-product inspection currently asks the user to type a host-issued opaque product identity;
- query requests are not snapshot-preconditioned;
- cell submission around line 362 sends only `{ source }`;
- successful cell results are rendered as arbitrary JSON;
- runtime refresh is correctly explicit after cell completion.

File:

```text
apps/telos-system/vite.config.ts
```

Current dev server is correctly loopback-bound to `127.0.0.1:3001`, but there is no System API proxy.

File:

```text
apps/telos-system/package.json
```

Current scripts are `dev`, `build`, and `typecheck`; there is no frontend test script yet.

## 3.2 Archon package authority and CLI

File:

```text
archon/src/cli.rs
```

Current anchors:

- `pub struct Cli` around line 58;
- `pub enum Command` around line 115;
- `Doc(DocArgs)` around line 146;
- `DocArgs` around line 510;
- `run` around line 838;
- `execute` around line 843;
- command dispatch around line 1154;
- private `Session` around line 3553;
- `open_session_with_details` / `impl Session` around line 3625;
- `doc_build` around line 3704;
- `serve_docs` around line 3844.

There is currently no `System` command.

The private CLI `Session` already does the correct package-manager work:

```text
locate Archon.toml
load manifest + lock
construct registry/cache/policy
resolve project graph
commit lock updates when permitted
select/load toolchain
choose output directory
```

Do **not** duplicate this logic inside `archon/src/system/`. The current private location in `cli.rs` is itself an implementation seam that should be extracted.

The existing `serve_docs` implementation is a lightweight hand-written `TcpListener` server suitable for static docs, not for a code-executing authenticated JSON service. It manually parses a small request buffer and must not become the System server by accretion.

File:

```text
archon/src/resolve.rs
```

Current authorities:

- `ResolvePolicy`
- `ResolveRequest`
- `ResolutionResult` around line 70
- `resolve_project_graph` around line 218

`ResolutionResult` already carries both `ProjectGraph` and `Arc<ResolvedPackageGraph>`.

File:

```text
archon/src/graph.rs
```

Important symbols:

```rust
pub struct ResolvedPackageGraph
pub fn root(&self) -> NodeId
pub fn production_closure(&self, roots: &[NodeId]) -> Vec<NodeId>
```

`production_closure` is the exact dependency-closure primitive the System host should use.

File:

```text
archon/src/build.rs
```

Important symbols:

- `RootRequest`
- `Builder`
- private `Builder::plan`
- `Builder::build_single_library`
- `Builder::run`
- `Builder::document`

`Builder` already assembles validated compiler plans after building dependency artifacts, but does not expose an “analyze and return compiler image” operation.

## 3.3 Compiler image and toolchain execution

File:

```text
telos-core/src/modules/package_image.rs
```

`PackageCompilerImage` around line 27 already retains everything the static System world needs:

```rust
pub struct PackageCompilerImage {
    pub project: ResolvedProjectId,
    pub identity: StableProjectRef,
    pub scope: ArtifactProjectionScope,
    pub projects: Arc<ProjectUniverse>,
    pub modules: Arc<CanonicalExternalModuleWorld>,
    pub linked: Arc<ExecutableLinkedProgram>,
    pub snapshot: Arc<SemanticSnapshot>,
    pub queries: Arc<CanonicalSemanticQueryImage>,
    pub dependency_fingerprints: Arc<CanonicalDependencyFingerprints>,
    pub documentation: Arc<DocumentationIndex>,
    pub external: Arc<dyn ExternalModuleAuthority>,
    pub source_digest: ArtifactDigest,
    // ...
}
```

`capture_from_resolved_root` is intentionally crate-private. The System implementation should not expose its private graph shape.

File:

```text
telos-core/src/modules/package_executable.rs
```

The existing private path is already ideal:

```text
ResolvedPackageGraph
    -> capture_resolved_graph(...)
    -> PackageCompilerImage + admitted dependency set
```

Current public/check paths throw the image away after validation. Add a narrow analysis operation here rather than making private compiler graph internals public.

File:

```text
telos-core/src/toolchain/plan.rs
```

`ResolvedBuildPlan` around line 274 has one explicit `root: PlanProjectId`. This is the reason C2 v1 should use exactly one selected root package.

File:

```text
telos-core/src/toolchain/validate.rs
```

`ValidatedBuildPlan` is the correct public precondition type for the new analysis operation.

File:

```text
telos-core/src/toolchain/execute.rs
```

`check_package` currently realizes the plan and then discards the captured semantic image. Add `analyze_package` alongside it.

## 3.4 Semantic static authority

File:

```text
telos-semantic/src/snapshot.rs
```

`SemanticSnapshot` around line 336 currently publishes, among other products:

- `store`
- `sources`
- `documentation`
- `surfaces`
- `dispatch`
- `callable_signatures`
- `callable_definitions`
- `conformance_index`
- `conformance_witness_plans`
- `derived_conformance_rules`
- `trait_dispatch_index`
- `field_signatures`
- `declarations`
- `type_aliases`
- `trait_headers`
- `trait_surfaces`
- `hierarchy`
- `diagnostics`
- `source_index`
- `module_products`
- `data_semantics`
- `enum_semantics`
- `class_instantiation`
- `static_definitions`
- `static_constants`
- `module_static_bindings`
- **`module_function_tables`**
- `module_routes`
- runtime dependency requirements
- snapshot completion status.

This is already a rich static browser/query authority. Do not create parallel class/trait/member tables in Archon.

File:

```text
telos-semantic/src/api_surface.rs
```

`ApiSurfaceProjection` around line 50:

```rust
pub struct ApiSurfaceProjection {
    pub symbols: Vec<PortableApiSymbol>,
    pub signatures: Vec<PortableApiSignature>,
    pub references: Vec<PortableApiReferenceV1>,
    pub relationships: Vec<PortableApiRelationship>,
    pub total_eligible: usize,
}
```

`build_api_surface` around line 2129 is the primary static projection entry point.

It already emits the important relationship kinds using compiler-owned identity:

```text
Contains
Inherits
ConformsTo
Refines
Requires
Implements
Overrides
MetaclassOf
InstanceOf
Subtypes
```

Do not re-derive these in the System host.

### Current top-level function/constant coverage gap

`telos-semantic/src/source_index/scope.rs` currently defines:

```rust
pub enum SourceDeclarationKind {
    Class,
    Data,
    TypeData,
    Trait,
    TypeAlias,
    IntrinsicType,
}
```

So the declaration loop in `build_api_surface` currently cannot emit top-level Function/Constant symbols merely by extending a match.

However, current semantic implementation **does** already contain canonical module functions:

File:

```text
telos-semantic/src/module_functions.rs
```

Key symbols:

```rust
pub enum ModuleBehaviorTarget
pub struct ModuleBehaviorRoute
pub struct ModuleBehaviorSurface
pub type ModuleFunctionTable = ModuleBehaviorSurface

pub fn callable_id_for_function(
    module: ModuleId,
    function: &FunctionDef,
) -> Option<CallableId>
```

`callable_id_for_function` constructs the canonical callable as:

```rust
CallableId::new(
    module_behavior_declaration(module),
    selector,
    DispatchSide::Instance,
)
```

File:

```text
telos-semantic/src/identity.rs
```

`module_behavior_declaration(module)` uses the reserved, non-source-spellable declaration name `"<module-behavior>"`.

Therefore:

**Requirement:** System function browsing must be driven from `SemanticSnapshot::module_function_tables` plus canonical `CallableId`/stable callable identity. Do not invent a function identity from source text or a display name.

Constants likewise have canonical semantic state:

```text
telos-semantic/src/static_constant.rs
StaticConstantId(pub SymbolId)
```

and stable transport identity exists as `StableStaticConstantRef`. The portable API entity model currently has `ModuleBinding` but no dedicated static-constant entity arm.

This creates a real C2 frontend/projection identity mismatch that must be fixed in P0/P2; see §6.

## 3.5 Portable presentation authority

File:

```text
telos-compiler-artifact/src/presentation.rs
```

Current symbols:

- `PortableApiEntityRefV1`
- `PortableApiSymbolKind`
- `PortableApiSymbol`
- `PortableApiRelationshipKind`
- `PortableApiRelationship`
- `PresentationSectionV1`

`PortableApiSymbolKind` already contains:

```text
Module
Class
Metaclass
Trait
Data
TypeAlias
Constant
Function
```

`PortableApiEntityRefV1` already contains, among others:

```text
Module
Declaration
Metaclass
Callable
Field
DataComponent
Variant
VariantField
AssociatedType
TypeMember
TypeParameter
StaticDomain
StaticCase
ModuleBinding
Foundation
```

Use `Callable(StableCallableRef)` for top-level module functions. A top-level constant can be presented through canonical `ModuleBinding` identity while its static-value query authority remains `StaticConstantId`/stable static constant metadata. Avoid adding a new artifact wire enum arm unless a concrete inability to preserve identity is proven.

## 3.6 Semantic query outcome authority

File:

```text
telos-semantic/src/types/outcome.rs
```

Current important types:

```rust
pub struct QueryBudget
pub struct CancellationToken
pub enum RelationOutcome<T = ()> {
    Proven { value: T, evidence: RelationEvidence },
    Refuted(RelationFailure),
    DynamicBoundary(DynamicBoundaryObligation),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}
```

The System mapping must preserve these distinctions. In particular:

```text
Proven        -> known true / known value
Refuted       -> known false
DynamicBoundary -> unknown or blocked with explicit reason
Blocked       -> blocked
Cancelled     -> cancelled
BudgetExceeded-> budgetExceeded
InternalFailure -> host/internal failure, not false
```

## 3.7 Persistent REPL state and embedding gap

File:

```text
telos-repl/src/repl.rs
```

Current symbols:

```rust
pub enum CellOutcome {
    Value(Value),
    Unit,
    Failed,
}

pub struct ReplSession {
    pub vm: VM,
    pub module: ObjRef,
    pub context: ModuleExecutionContext,
    pub cwd: PathBuf,
    pub next_cell: usize,
    pub history: Vec<String>,
}

pub fn ReplSession::eval(&mut self, src: &str) -> CellOutcome
```

`eval` already implements the correct persistent-cell lifecycle:

```text
normalize source
parse/classify expression vs statement
process cell dependencies
compile closure with prior bindings
VM::run_cell
store `_` for expression values
preserve prior runtime state
```

But it is not an embeddable backend API:

- parse/compile/dependency/fatal paths write to stderr;
- `CellOutcome::Failed` erases the typed failure category;
- runtime reporting is terminal-oriented;
- `ValueExt::to_string_guarded` intentionally sends `toString`.

The System host must not call `ReplSession::eval` and scrape output. Extract the execution engine into a presentation-neutral library.

File:

```text
telos-repl/src/snapshot.rs
```

`ReplSnapshot` is completion/intelligence support, not a general live-object snapshot. Do not stretch it into the System runtime browser.

## 3.8 VM execution-control insertion point

File:

```text
telos-core/src/vm/dispatch.rs
```

`VM::run_until_inner(base_frames)` is the per-opcode interpreter loop.

At the head of every iteration, after confirming the frame stack has not drained, it already executes the single GC safepoint before reading the frame/opcode:

```rust
if self.frames.len() <= base_frames {
    // return
}

self.service_gc_safepoint();

let frame = *self.frames.last().unwrap();
// fetch opcode
```

This is the correct primary insertion point for:

```text
charge one execution unit
check cancellation
check deadline
check aggregate allocation state
```

Do not add a separate check to every bytecode arm.

Long-running native primitives that can perform guest-proportional work inside one VM opcode still require explicit budget polling/charging at their loops.

File:

```text
telos-core/src/vm/api.rs
```

`VM::run_cell(module, closure)` around line 527 already owns the cell boundary and calls `unwind_cell` after the drive.

File:

```text
telos-core/src/error.rs
```

`VmDriveError` currently distinguishes:

```rust
Guest(PhError)
Fatal(FatalVmFault)
```

Resource termination needs a typed non-string cause. Whether it is represented as a new guest `RuntimeError`/`PhError` resource case or an additional host-facing drive variant must be decided so that:

- guest exceptions remain catchable according to existing semantics;
- host cancellation/budget exhaustion cannot accidentally be swallowed by ordinary Telos `try/catch` unless explicitly specified;
- recoverable cell termination can unwind to the cell boundary;
- unrecoverable VM faults still transition the VM to terminal state.

The preferred design is a **host execution-control plane distinct from ordinary guest exceptions**, propagated through `VmDriveError` or an adjacent typed drive outcome.

## 3.9 Runtime object inspection primitives

File:

```text
telos-core/src/heap/module.rs
```

`ModuleObject` exposes raw:

```rust
pub id: ModuleId,
pub globals: Vec<Value>,
pub static_constants: HashMap<Symbol, Value>,
pub name_to_slot: HashMap<Symbol, usize>,
```

These are suitable roots for a session runtime view.

File:

```text
telos-core/src/heap/instance.rs
```

`InstanceObject` exposes:

```rust
pub class: ClassId,
pub slots: Box<[Value]>,
```

File:

```text
telos-core/src/heap/class.rs
```

`ClassObject` exposes raw object-model facts:

```rust
pub name: String,
pub class: ClassId,
pub superclass: Option<ClassId>,
pub field_slots: IndexMap<Symbol, u16>,
pub field_count: u16,
pub static_slots: Box<[Value]>,
```

The `field_slots` table plus superclass chain can map stored instance slot offsets to raw field names without calling a getter.

File:

```text
telos-core/src/heap/mod.rs
```

Current relevant methods:

```rust
pub(crate) fn iter_objects(...)
pub fn try_get(&self, id: ObjRef) -> Option<&Object>
```

`iter_objects` must remain non-public for System. The runtime browser should traverse approved roots and use `try_get` for references it actually reaches.

File:

```text
telos-core/src/vm/associated.rs
```

Current public canonical join:

```rust
pub fn resolve_declaration_class(
    &self,
    decl: &DeclarationId,
) -> Result<ClassId, RuntimeError>
```

Use this to build static-declaration ↔ runtime-class mappings.

---

# 4. Target implementation architecture

The final process boundary should be:

```text
                         browser
                            │
                            │ same origin
                            ▼
                    apps/telos-system
                            │
             /_telos/system/v1/*
                            │
                            ▼
┌─────────────────────────────────────────────────────┐
│ archon system                                       │
│                                                     │
│  HTTP/security layer                                │
│      │                                              │
│      ├── EnvironmentCatalog                         │
│      │      └── ResolvedPackageGraph                │
│      │                                              │
│      └── SystemSessionManager                       │
│              │                                      │
│              ├── StaticSessionWorld ─────────────┐  │
│              │   PackageCompilerImage            │  │
│              │   SemanticSnapshot                │  │
│              │   ApiSurfaceProjection            │  │
│              │   StaticIdentityRegistry          │  │
│              │                                   │  │
│              └── RuntimeWorker                   │  │
│                  telos-interactive session       │  │
│                  VM                              │  │
│                  RuntimeIdentityRegistry         │  │
│                  request-id result cache         │  │
│                                                 │  │
└─────────────────────────────────────────────────┼──┘
                                                  │
                     compiler/runtime authority ──┘
```

Internal ownership must be explicit:

```rust
struct SystemSession {
    static_world: Arc<StaticSessionWorld>,
    runtime: RuntimeWorkerHandle,
    created_at: Instant,
    last_used: Atomic/Mutex state,
}

struct StaticSessionWorld {
    environment_id: EnvironmentId,
    root_package_key: PackageIdentityKey,
    closure: Vec<PackageIdentityKey>,
    snapshot_version: SnapshotVersion,
    image: Arc<PackageCompilerImage>,
    snapshot: Arc<SemanticSnapshot>,
    projection: Arc<SystemStaticProjection>,
    identities: StaticIdentityRegistry,
    products: ArtifactProductRegistry,
}

struct RuntimeWorkerState {
    interactive: telos_interactive::InteractiveSession,
    runtime_version: u64,
    identities: RuntimeIdentityRegistry,
    recent_requests: RequestResultCache,
}
```

The exact Rust names can change, but do not merge immutable static authority and mutable runtime state into one mutex-protected object.

---

# 5. Required file/ownership changes

## New Archon modules

Create:

```text
archon/src/project_session.rs
archon/src/system/mod.rs
archon/src/system/server.rs
archon/src/system/security.rs
archon/src/system/protocol.rs
archon/src/system/catalog.rs
archon/src/system/session_manager.rs
archon/src/system/static_world.rs
archon/src/system/static_projection.rs
archon/src/system/identity.rs
archon/src/system/query.rs
archon/src/system/runtime_worker.rs
archon/src/system/runtime_projection.rs
archon/src/system/limits.rs
archon/src/system/assets.rs
```

Do not implement all logic in `cli.rs`.

## New shared interactive crate

Preferred:

```text
telos-interactive/
    Cargo.toml
    src/lib.rs
    src/session.rs
    src/cell.rs
    src/diagnostic.rs
```

Add it to the root workspace and make both `telos-repl` and `archon` depend on it.

## Modified compiler/runtime files

Expected:

```text
telos-core/src/modules/package_executable.rs
telos-core/src/toolchain/execute.rs
telos-core/src/toolchain/mod.rs            # if re-export needed
telos-core/src/error.rs
telos-core/src/vm/mod.rs
telos-core/src/vm/dispatch.rs
telos-core/src/vm/api.rs                   # cell control boundary if needed
telos-core/src/vm/gc.rs                    # only if allocation census/control couples here
```

Only add additional VM/native files when tests prove a long-running primitive can evade the main opcode budget.

## Modified semantic/presentation files

Expected:

```text
telos-semantic/src/api_surface.rs
telos-semantic/tests/semantic/...          # existing API-surface integration lane
telos-compiler-artifact/src/presentation.rs # only if validation/projection needs it; avoid wire expansion if possible
telos-compiler-artifact/tests/presentation_test.rs
```

## Modified frontend files

Expected:

```text
apps/telos-system/src/lib/system-api.ts
apps/telos-system/src/app.tsx
apps/telos-system/vite.config.ts
apps/telos-system/package.json             # only if adding frontend test runner
apps/telos-system/src/**/*.test.*          # recommended
```

---

# 6. P0 — Repair and freeze the operational wire contract

**Do this before writing the server.** There is no deployed producer to remain compatible with, so now is the least expensive time to correct the contract.

## P0.1 Replace arbitrary multi-root session creation

Change:

```ts
packageIdentityKeys: PackageIdentityKey[]
```

to:

```ts
rootPackageIdentityKey: PackageIdentityKey
```

in:

```text
createSessionRequestSchema
systemSessionSchema
app.tsx selection state
```

Suggested session response:

```ts
export const systemSessionSchema = z.strictObject({
  sessionId: sessionIdSchema,
  environmentId: environmentIdSchema,
  rootPackageIdentityKey: packageIdentityKeySchema,
  snapshotVersion: snapshotVersionSchema,
  runtimeVersion: runtimeVersionSchema,
});
```

The host computes the closure. Do not return a user-supplied package list as if it were validated closure authority. If the UI needs to show the resolved closure, get it from `BrowserSnapshot.packages`.

## P0.2 Correct top-level static entity identity

The current frontend models every `BrowserDeclaration` with `DeclarationIdentityKey` even though it includes `kind: "function"` and `kind: "constant"`.

That is not semantically correct in the current compiler:

```text
class/trait/data/type alias -> DeclarationId
module function           -> CallableId
static constant           -> StaticConstantId / module binding identity
```

Add distinct branded host keys:

```ts
export const callableIdentityKeySchema =
  z.string().min(1).brand<"CallableIdentityKey">();

export const staticConstantIdentityKeySchema =
  z.string().min(1).brand<"StaticConstantIdentityKey">();
```

Make the browser entity a discriminated union by `kind`.

Conceptually:

```ts
const nominalBrowserDeclarationSchema = z.strictObject({
  identityKey: declarationIdentityKeySchema,
  // ...
  kind: z.enum([
    "class",
    "metaclass",
    "trait",
    "dataProduct",
    "dataSum",
    "typeAlias",
  ]),
});

const functionBrowserDeclarationSchema = z.strictObject({
  identityKey: callableIdentityKeySchema,
  // ...
  kind: z.literal("function"),
});

const constantBrowserDeclarationSchema = z.strictObject({
  identityKey: staticConstantIdentityKeySchema,
  // ...
  kind: z.literal("constant"),
});

export const browserDeclarationSchema = z.discriminatedUnion("kind", [
  // split nominal cases as required by Zod
  functionBrowserDeclarationSchema,
  constantBrowserDeclarationSchema,
  // nominal cases
]);
```

If Zod's discriminated-union constraints make grouping awkward, use a normal union of strict objects. Preserve the static TypeScript distinction.

Extend the heterogeneous canonical key union with callable/constant keys.

Keep declaration-only relation queries declaration-only. Do not make a callable valid input to `classInheritance`.

Add explicit lookup query cases if top-level function/constant inspection is required:

```ts
{ kind: "callableLookup", callableIdentityKey }
{ kind: "constantLookup", staticConstantIdentityKey }
```

Alternatively, filter `declarationLookup` choices to nominal declarations and leave function/constant details entirely in BrowserSnapshot for C2 v1. The host must not reinterpret a callable key as a declaration key.

## P0.3 Publish artifact products

Add:

```ts
browserArtifactProductSchema
```

with at least:

```text
identityKey
packageIdentityKey
kind
label
```

Add:

```ts
artifactProducts: z.array(browserArtifactProductSchema)
```

to `browserSnapshotSchema`.

Only advertise products the host can actually inspect with a bounded serializer.

Delete the free-text product-id control in `app.tsx`; populate a select from `browser.artifactProducts`.

## P0.4 Add query snapshot precondition

Change the POST query request to include:

```ts
expectedSnapshotVersion: snapshotVersionSchema
```

The UI passes `browser.snapshotVersion`.

The host returns HTTP `409` on mismatch and includes the current version in the structured API error.

## P0.5 Make cell submission retry-safe

Change:

```ts
{ source }
```

to:

```ts
{
  requestId: z.string().uuid(),
  expectedRuntimeVersion: runtimeVersionSchema,
  source: z.string()
}
```

Generate `requestId` in the browser with `crypto.randomUUID()` when a new user action is submitted.

**Important:** retries of the same logical submission must reuse the same `requestId`; a new click after the user edits/re-submits gets a new ID.

## P0.6 Replace arbitrary cell JSON with runtime-value DTO

Use one representation for cell values and runtime slots.

Recommended:

```ts
const runtimeScalarSchema = z.discriminatedUnion("type", [
  z.strictObject({ type: z.literal("nil") }),
  z.strictObject({ type: z.literal("bool"), value: z.boolean() }),
  z.strictObject({ type: z.literal("int"), value: z.string() }),
  z.strictObject({ type: z.literal("float"), value: z.number() }),
  z.strictObject({
    type: z.literal("string"),
    value: z.string(),
    truncated: z.boolean(),
  }),
  z.strictObject({ type: z.literal("symbol"), value: z.string() }),
]);

const runtimeValueSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("scalar"), scalar: runtimeScalarSchema }),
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
      "byteLimit",
      "unsupportedRuntimeKind",
    ]),
  }),
]);
```

Use decimal text for arbitrary-precision integers. Do not coerce them to JS `number`.

Successful cells should distinguish:

```text
unit
value(runtimeValue)
```

Do not invoke `toString` to produce a result.

## P0.7 Add explicit runtime snapshot truncation

Add a summary such as:

```ts
truncation: {
  objectLimitReached: boolean,
  slotLimitReached: boolean,
  depthLimitReached: boolean,
  byteLimitReached: boolean,
}
```

A partial graph must not look complete.

## P0.8 Add structured API errors

Replace arbitrary `jsonValueSchema` as the API error contract with a strict envelope:

```ts
{
  error: {
    code:
      | "invalidRequest"
      | "staleCatalog"
      | "staleSnapshot"
      | "staleRuntime"
      | "requestIdConflict"
      | "unknownSession"
      | "resourceLimit"
      | "hostUnavailable"
      | "forbiddenOrigin"
      | "invalidHost"
      | "internal",
    message: string,
    currentSnapshotVersion?: SnapshotVersion,
    currentRuntimeVersion?: RuntimeVersion,
  }
}
```

## P0.9 Add Vite proxy for development

In:

```text
apps/telos-system/vite.config.ts
```

add a development-only proxy for:

```text
/_telos/system/v1/
```

to an explicitly configured local Archon System port.

Do not solve development integration by enabling wildcard CORS.

## P0 acceptance gates

Run:

```bash
corepack pnpm --dir apps/telos-system typecheck
corepack pnpm --dir apps/telos-system build
```

Add focused schema/unit tests before live host work if the app test harness is introduced.

Acceptance facts:

- one package root can be selected;
- opaque artifact product keys are discoverable;
- function/constant identities cannot be passed as declaration IDs;
- query/cell version preconditions are present;
- cell result no longer accepts arbitrary JSON;
- no disconnected-host mock facts are introduced.

---

# 7. P1 — Extract reusable Archon project/session authority

The private CLI `Session` in `archon/src/cli.rs` is currently the correct logic in the wrong ownership location for a second Archon frontend.

## P1.1 Create `archon/src/project_session.rs`

Move or refactor the shared package/toolchain opening logic into a crate module.

Recommended internal type:

```rust
pub(crate) struct ProjectSession {
    pub graph: ProjectGraph,
    pub toolchain: Toolchain,
    pub output_dir: PathBuf,
}
```

If the word “Session” becomes confusing next to System sessions, prefer:

```rust
pub(crate) struct ProjectContext
```

Move the equivalent of:

```text
open_session_with_details
Session::open
Session::open_project
Session::builder
```

out of `cli.rs`.

`cli.rs` should become a consumer of this module. The System host becomes the second consumer.

Do not copy resolution/lock/toolchain logic.

## P1.2 Preserve current lock semantics

System startup must use the same policy as other Archon commands:

- honor `--locked`;
- realize registry dependencies through the same cache;
- commit candidate lock changes only under the same rules;
- select the same toolchain;
- use the same graph identity.

Do not add a “browser resolver.”

## P1 tests

Move existing CLI/session tests as needed and add focused tests for shared opening behavior. Existing check/build/run behavior must remain unchanged.

Gate:

```bash
cargo +nightly-2026-07-10 test -p archon --lib
cargo +nightly-2026-07-10 check -p archon --all-targets
```

---

# 8. P2 — Add `archon system` host shell and security boundary

## P2.1 Add CLI command

In `archon/src/cli.rs`, add:

```rust
System(SystemArgs)
```

to `Command`.

Suggested arguments:

```text
--manifest-path <FILE>
--toolchain <PATH/SELECTOR>       # reuse existing flattened toolchain args
--locked
--port <u16>                      # default 0 / ephemeral
--open / --no-open
--idle-timeout <duration>
--max-sessions <usize>
--dev-frontend-origin <origin>    # explicit development-only mode
```

Do **not** add a general `--host 0.0.0.0` option in C2 v1.

Dispatch:

```rust
Command::System(args) => system(args)
```

with implementation delegated to `archon::system`.

## P2.2 Add a maintained HTTP stack

`archon/Cargo.toml` currently has no async HTTP framework.

Add a maintained HTTP stack for System only. The intended architecture is:

```text
Tokio runtime
    + Axum router
    + tower/tower-http middleware/static serving
```

Keep ordinary Archon commands synchronous. `archon system` can construct/run the async runtime inside its command branch.

Do not move the VM itself onto arbitrary async tasks. Runtime VMs remain on dedicated worker threads.

## P2.3 Router shape

Implement in:

```text
archon/src/system/server.rs
```

Conceptually:

```rust
Router::new()
    .route("/_telos/system/v1/environments", get(...))
    .route("/_telos/system/v1/sessions", post(...))
    .route("/_telos/system/v1/sessions/{id}/browser", get(...))
    .route("/_telos/system/v1/sessions/{id}/queries", post(...))
    .route("/_telos/system/v1/sessions/{id}/cells", post(...))
    .route("/_telos/system/v1/sessions/{id}/runtime", get(...))
    .route("/_telos/system/v1/sessions/{id}", delete(...))
    // static assets after API namespace
```

Unknown `/_telos/system/v1/*` routes must return JSON 404 and never SPA HTML.

## P2.4 Security middleware

Implement in:

```text
archon/src/system/security.rs
```

Enforce before session lookup:

### Listener
Bind only to:

```text
127.0.0.1:<port>
```

for C2 v1.

### Exact Host
Capture the actual listener authority after binding. Accept only that Host authority.

Do not accept arbitrary `localhost`, alternate loopback names, or rebinding hostnames merely because they resolve to loopback.

### Origin
For state-changing requests (`POST`, `DELETE`), require exact same-origin `Origin`, except explicitly configured Vite development origin.

### Browser credential
Generate a high-entropy process-local credential at server startup.

Set an HTTP-only, host-only, `SameSite=Strict` cookie when serving the System app. Require it on API requests.

Session IDs are locators, not authentication credentials.

### CORS
Do not emit `Access-Control-Allow-Origin: *`.

### Content type/body
Require JSON for JSON mutation routes and reject oversized request bodies before deserialization.

### Fetch metadata
Where available, reject clearly cross-site mutation requests using `Sec-Fetch-Site`.

## P2.5 Static asset serving

Implement in:

```text
archon/src/system/assets.rs
```

Production must serve the built `apps/telos-system` output without invoking Node.

Select an installation/build packaging mechanism consistent with Archon's existing toolchain packaging. The implementation must define where the prebuilt System assets are installed and how `archon system` locates them.

Do not use the manual `serve_docs` path parser for System.

## P2.6 Environment catalog

Implement in:

```text
archon/src/system/catalog.rs
```

At host startup, retain:

```rust
struct EnvironmentCatalogState {
    generation: CatalogGeneration,
    graph: Arc<ResolvedPackageGraph>,
    // opaque key ↔ NodeId maps
}
```

Issue opaque package keys for selectable roots.

Do not expose `NodeId` itself.

The initial environment can correspond to the single project/workspace context opened by Archon. `environmentId` must carry a catalog generation or map to one in host state.

On `POST sessions`, reject a package key issued by a different generation.

## P2 focused tests

Create:

```text
archon/tests/system_security.rs
archon/tests/system_catalog.rs
```

Required tests:

- listener address is loopback;
- hostile Host rejected;
- foreign Origin rejected for mutation;
- missing/incorrect browser credential rejected;
- wrong content type rejected;
- request-size limit enforced;
- API 404 is JSON, not SPA;
- static `..`, encoded traversal, backslash traversal cannot escape asset root;
- a package key from one catalog generation is invalid in another;
- catalog-selected root maps to the exact `ResolvedPackageGraph::NodeId`.

---

# 9. P3 — Add canonical package analysis without artifact round-trip

This is the first required `telos-core` API addition.

## P3.1 Add internal resolved-graph image return

File:

```text
telos-core/src/modules/package_executable.rs
```

Add a crate-private helper adjacent to `check_package_from_resolved_graph`:

```rust
pub(crate) fn analyze_package_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<PackageCompilerImage, TeloscArtifactError> {
    let (image, _admitted) = capture_resolved_graph(&graph, universe, limits)?;
    Ok(image)
}
```

Use the existing `capture_resolved_graph` path. Do not rebuild dependency admission or semantic composition.

The returned `PackageCompilerImage` already keeps its composed external authority alive through its internal retained base.

## P3.2 Add public toolchain operation

File:

```text
telos-core/src/toolchain/execute.rs
```

Add:

```rust
pub fn analyze_package(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<PackageCompilerImage, PlanExecutionError>
```

Implementation shape:

```rust
let graph = realize_graph(plan, universe, limits)?;
let image = analyze_package_from_resolved_graph(graph, universe, limits)?;
Ok(image)
```

Reuse the same error mapping as `check_package`.

Re-export from `telos-core/src/toolchain/mod.rs` if the module does not already expose it.

### Requirements

- exact same plan validation as check/build;
- exact same dependency artifact admission;
- no source initializer execution;
- no forced root `.telosc` freeze;
- no temporary file used merely to pass the snapshot to Archon;
- no public exposure of private compiler graph structs.

## P3.3 Add `Builder::analyze`

File:

```text
archon/src/build.rs
```

Add a public method to `Builder`:

```rust
pub fn analyze(
    &mut self,
    root: usize,
    target: &SelectedBuildTarget,
) -> Result<PackageCompilerImage, BuildError>
```

or a result wrapper if dependency artifacts/provenance are useful.

Implementation must mirror the existing `BuildAction::Check` preparation:

1. call `build_dependencies()`;
2. construct the root plan using the existing private `plan(...)`;
3. validate the plan;
4. call `telos_core::toolchain::analyze_package`;
5. return the image.

Do not expose `Builder::plan` solely for the System host; that would leak orchestration details to the caller.

## P3 tests

Add focused core tests proving:

- `analyze_package` produces a `PackageCompilerImage`;
- the image snapshot is the same semantic authority as check/build for the same plan;
- dependency artifacts are admitted;
- source root is not frozen to an artifact as a side effect;
- no module initializer/runtime side effect occurs.

Add Archon integration test proving `Builder::analyze` on a package with a deliberately observable initializer does not execute it.

Suggested gates:

```bash
cargo +nightly-2026-07-10 test -p telos-core --test <focused-package-analysis-test>
cargo +nightly-2026-07-10 test -p archon --test <focused-system-analysis-test>
cargo +nightly-2026-07-10 check -p telos-core -p archon
```

---

# 10. P4 — Complete compiler-owned static API projection

Do not build BrowserSnapshot by scanning `SemanticSnapshot` ad hoc inside Archon when the same fact belongs in API presentation.

## P4.1 Extend module-function projection

File:

```text
telos-semantic/src/api_surface.rs
```

After ordinary source declarations for a module, iterate:

```rust
snapshot.module_function_tables.get(module_id)
```

and project accepted callable routes.

Use:

```rust
to_stable_callable_with_context(callable, identity_context)
```

for identity.

Emit `PortableApiSymbolKind::Function`.

Use `PortableApiEntityRefV1::Callable(...)`.

Populate the structured signature from `snapshot.callable_signatures`; do not reconstruct parameter/return types from source syntax or display text.

Preserve exact selector distinction, including getter-vs-method selector identity.

Do not flatten typed multi-arm route semantics into a made-up untyped function if the canonical route product cannot represent the surface. Use the existing route/callable authority and add a focused presentation representation only if tests demonstrate a gap.

### Function containment

Emit a canonical `Contains` edge from the module entity to the function callable entity if the API-surface relationship model expects top-level containment.

## P4.2 Extend static constant projection

Use current static/module-binding products.

Preferred presentation identity:

```text
PortableApiEntityRefV1::ModuleBinding {
    module: stable module ref,
    name
}
```

because this arm already exists on the portable presentation wire.

Associate it with the exact `StaticConstantId`/stable static constant in the in-memory projection where needed to query static value products.

Emit:

```text
PortableApiSymbolKind::Constant
```

and module containment.

Do **not** add a new `PortableApiEntityRefV1` wire tag merely to make the System host easier unless the existing `ModuleBinding` identity is proven insufficient.

## P4.3 Prove ordinary relationship parity

Retain existing relationship generation for:

```text
Inherits
Subtypes
ConformsTo
Refines
Requires
Implements
Overrides
MetaclassOf
InstanceOf
Contains
```

Add tests that module-function/constant projection does not perturb existing class/metaclass/trait graphs.

## P4 tests

Extend the existing semantic API-surface test lane with fixtures containing:

- top-level function;
- getter-form function vs zero-argument method-form function;
- overloaded/exact-selector function family where currently legal;
- static constant;
- same function/constant leaf name in two modules;
- ordinary class/metaclass/trait relations in the same package.

Extend artifact presentation round-trip tests only where the richer symbols are persisted.

Acceptance:

- function identity round-trips as stable callable identity;
- constant identity is canonical module binding/static identity;
- no name-based identity;
- existing relation set remains unchanged.

---

# 11. P5 — Build the immutable System static world

Implement in:

```text
archon/src/system/static_world.rs
archon/src/system/static_projection.rs
archon/src/system/identity.rs
```

## P5.1 Select one root and exact production closure

On session creation:

1. resolve `rootPackageIdentityKey` to exact `NodeId`;
2. call:
   ```rust
   graph.production_closure(&[root])
   ```
3. retain closure in deterministic topological order;
4. reject stale catalog keys before compilation.

Do not accept multiple roots in one C2 v1 session.

## P5.2 Analyze the source root

Use the extracted `ProjectContext`/`Builder::analyze`.

Retain the resulting `PackageCompilerImage` in `Arc`.

The immutable world owns:

```rust
Arc<PackageCompilerImage>
Arc<SemanticSnapshot>
```

Do not clone large semantic tables into Archon-specific mirrors.

## P5.3 Identity registry

Implement typed host registries.

Recommended strategy:

```rust
struct StaticIdentityRegistry {
    packages: BiMap/forward+reverse maps,
    modules: ...,
    declarations: ...,
    callables: ...,
    constants: ...,
    members: ...,
    artifact_products: ...,
}
```

Keys are random/opaque or process-secret-derived identifiers.

The reverse side stores canonical stable identity objects, not debug strings.

A package/module/declaration/callable with the same display name in different modules/packages must receive different keys.

### Member keys

A member key must preserve the canonical effective member identity:

- field → stable field identity;
- callable/method → exact stable callable identity;
- variant/data member → corresponding stable portable entity;
- target-owned effective member remains distinct from implementation provenance.

Do not key a method by `{ownerName, selectorText}`.

## P5.4 Snapshot version

Create a host-issued opaque `SnapshotVersion` once when the immutable world is published.

It must not be `SemanticSnapshot::id` serialized directly.

For C2 v1 it never changes during the session.

## P5.5 Map API surface to BrowserSnapshot

Map symbol/entity kinds deliberately.

Relationship mapping:

| Portable relationship | System kind |
|---|---|
| `Contains` | `contains` |
| `Inherits` where source/target are declaration/class entities | `classInheritance` |
| `Inherits` where source/target are metaclass entities | `metaclassInheritance` |
| `MetaclassOf` | `metaclassOf` |
| `InstanceOf` | `instanceOf` |
| `Subtypes` | `properSubtype` |
| `ConformsTo` | `traitConformance` |
| `Refines` | `traitRefinement` |
| `Requires` | `traitRequirement` |
| `Implements` | `traitImplementation` |
| `Overrides` | `memberOverride` |

Never infer metaclass inheritance from class inheritance in Archon.

## P5.6 Artifact product catalog

Populate `artifactProducts` from validated available products.

Begin with a deliberately small set. Examples may include:

```text
presentation
semantic/query summary
query image metadata
```

Do not expose the entire compiler object graph as arbitrary recursive JSON.

Each product adapter must have:

```text
bounded size
stable schema/tag
clear unavailable behavior
no process-local IDs
```

## P5.7 Browser endpoint

`GET /sessions/{id}/browser` becomes a pure immutable read.

It may cache the already-built BrowserSnapshot DTO or a serialization-ready projection because the static world cannot change.

Do not acquire the runtime-worker lock.

## P5 static acceptance tests

Create fixtures proving:

- package initializer not executed by session creation/browser GET;
- exact root closure;
- duplicate names across modules remain distinct;
- function and constant identities are correct;
- metaclass/class/proper-subtype edges remain distinct;
- member override edge resolves exact member identities;
- source-free dependency presentation is included where validated artifact products provide it;
- `snapshotVersion` remains unchanged after multiple reads.

---

# 12. P6 — Implement bounded semantic and artifact queries

File:

```text
archon/src/system/query.rs
```

## P6.1 Enforce snapshot precondition first

Before key lookup/query execution:

```text
request.expectedSnapshotVersion == session.snapshotVersion
```

Else return structured HTTP `409`.

## P6.2 Key resolution

Resolve opaque keys through the typed static identity registry.

An unknown/stale key is a request/protocol error.

It is **not**:

```text
semantic unknown
semantic false
unavailable proof
```

## P6.3 Fast exact published relations

For direct browser relation checks that correspond to already-published API-surface edges, the host may answer from an indexed immutable relation set as a compiler-owned product projection.

Do not claim a relation is false merely because an edge is absent if the projection's completeness contract does not establish closed-world completeness for that relation.

Where semantic relation checking is required, call the owning semantic relation/query API.

## P6.4 Preserve `RelationOutcome`

Map exactly:

```text
Proven        -> known
Refuted       -> known with `holds: false`
DynamicBoundary -> unknown with reason
Blocked       -> blocked
Cancelled     -> cancelled
BudgetExceeded-> budgetExceeded
InternalFailure -> HTTP/internal or explicit unavailable, never known false
```

Use a fresh bounded `QueryBudget` per request and a request cancellation token.

Do not raise global semantic budgets to make browser queries convenient.

## P6.5 Conformance query

Map selected declaration and trait keys back to canonical static identities.

Use compiler semantic conformance authority.

Do not answer trait conformance from runtime class ancestry.

## P6.6 Artifact inspection

Resolve `ArtifactProductIdentityKey` only from the session's published product registry.

Bound serialization.

If a product is unavailable for an artifact/dependency, return the existing `unavailable` query outcome rather than constructing an approximation from strings.

## P6 tests

Include:

```text
known true
known false/refuted
blocked
dynamic/unknown
budget exceeded
cancelled
invalid key
stale snapshot version
unavailable artifact product
```

The key test is epistemic correctness: no non-success outcome becomes `false`.

---

# 13. P7 — Extract a presentation-neutral persistent interactive engine

Create `telos-interactive`.

## P7.1 Workspace wiring

Modify root `Cargo.toml`:

```text
members
default-members
```

Add `telos-interactive`.

Modify:

```text
telos-repl/Cargo.toml
archon/Cargo.toml
```

to depend on it.

The new crate must not depend on `reedline`, terminal styling, or Archon.

## P7.2 Move the execution state machine, not terminal policy

Move/refactor the persistent state currently in `ReplSession`:

```text
VM
interactive module
ModuleExecutionContext
cwd/session source context
next cell number
history
dependency processing
compile closure
run cell
`_` result binding
```

Recommended type:

```rust
pub struct InteractiveSession {
    vm: VM,
    module: ObjRef,
    context: ModuleExecutionContext,
    cwd: PathBuf,
    next_cell: usize,
    history: Vec<String>,
}
```

Expose the minimum VM inspection access needed by the Archon runtime worker, preferably through explicit methods rather than all fields `pub`.

## P7.3 Structured cell result

Do not return `Failed`.

Recommended shape:

```rust
pub enum InteractiveCellOutcome {
    Value(Value),
    Unit,
    ParseFailure(Vec<InteractiveDiagnostic>),
    DependencyFailure(Vec<InteractiveDiagnostic>),
    CompileFailure(Vec<InteractiveDiagnostic>),
    RuntimeFailure(Vec<InteractiveDiagnostic>),
    Cancelled(Vec<InteractiveDiagnostic>),
    BudgetExceeded(Vec<InteractiveDiagnostic>),
    Fatal(FatalVmFault),
}
```

The exact grouping can differ, but typed terminal cause must survive.

## P7.4 Diagnostics

Use existing typed syntax/compiler/runtime diagnostic data and pure presenter infrastructure.

The new crate may adapt typed diagnostics into a neutral struct:

```rust
pub struct InteractiveDiagnostic {
    pub severity: ...,
    pub code: String,
    pub message: String,
    pub range: Option<SourceRange>,
}
```

Do not emit stdout/stderr from the library.

If a runtime error only has terminal-rendered form at one point, fix the typed runtime diagnostic boundary rather than parse its rendered text.

## P7.5 Preserve terminal REPL behavior

Refactor `telos-repl/src/repl.rs` into a thin adapter.

The terminal REPL may continue using `ValueExt::to_string_guarded` because its explicit value-echo contract allows a `toString` send.

The System host must never use that renderer for passive inspection or its result DTO.

## P7 tests

Run all existing REPL tests and add shared-engine tests.

Required equivalence:

- prior cells visible to later cells;
- `_` behavior unchanged;
- parse/compile/runtime failures preserve session boundary hygiene;
- no stderr from `telos-interactive`;
- terminal REPL still renders accepted diagnostics;
- a raw expression result is available as `Value`.

---

# 14. P8 — Add VM execution control for browser-exposed code

Do not expose `POST /cells` as production-ready before this phase.

## P8.1 Define execution-control state

Add a VM-owned control structure, likely in a new:

```text
telos-core/src/vm/execution_control.rs
```

or `vm/control.rs` if conceptually appropriate without conflating language control transfers.

Recommended concepts:

```rust
pub struct ExecutionBudget {
    pub max_steps: u64,
    pub max_allocated_bytes: u64,
    pub deadline: Option<Instant>,
}

#[derive(Clone)]
pub struct ExecutionCancellation {
    // Arc<AtomicBool> or equivalent
}

pub struct ExecutionControl {
    budget: ExecutionBudget,
    cancellation: ExecutionCancellation,
    steps: u64,
    allocation_baseline: ...,
}
```

Do not reuse semantic `QueryBudget`; runtime guest execution and semantic query work are different budgets.

## P8.2 VM ownership field

Add optional/active cell execution control to `VM`.

The normal CLI/program runtime may use “unbounded/default” policy unless the owning runtime specification chooses broader defaults.

The System worker installs a bounded control for each cell attempt.

## P8.3 Charge at `run_until_inner`

File:

```text
telos-core/src/vm/dispatch.rs
```

At the loop head, after the drained-frame check and before guest instruction work:

```rust
self.check_execution_control()?;
self.service_gc_safepoint();
```

or combine the host checks with the existing safepoint service if benchmarks justify it.

The check must:

- increment/charge one instruction unit;
- observe cancellation;
- observe deadline;
- observe aggregate allocation budget;
- return a typed drive termination.

This location covers nested bytecode drives too because they use the same `run_until_inner`.

## P8.4 Long native operations

Audit native primitives that loop over guest-sized collections/bytes/strings or may block.

A single opcode may enter Rust and perform O(n) work without returning to the dispatch loop.

Add an explicit lightweight charge/poll helper for such loops only where the operation can materially evade the cell budget.

Do not mechanically inject checks into every primitive.

## P8.5 Aggregate allocation control

Current heap/resource controls include per-allocation/per-container limits, but that is not enough: guest code can repeatedly allocate individually legal objects.

Implement a VM/session allocation census or budget that can bound aggregate managed growth for an admitted cell/session.

Prefer deterministic managed allocation accounting over process RSS.

The design must work with GC:

```text
allocation increases charged bytes
collection may lower live managed census
cell/session budget is checked at safe points
```

Do not make the host kill the VM thread on memory pressure.

## P8.6 Typed termination plane

Resource cancellation/budget expiry must not accidentally become a catchable ordinary guest exception unless that is explicitly the runtime contract.

Recommended host-facing outcome concept:

```rust
pub enum VmDriveError {
    Guest(PhError),
    Resource(VmResourceTermination),
    Fatal(FatalVmFault),
}
```

with:

```rust
pub enum VmResourceTermination {
    Cancelled,
    StepBudgetExceeded { limit: u64, used: u64 },
    AllocationBudgetExceeded { limit: u64, used: u64 },
    DeadlineExceeded,
}
```

This is preferable to encoding resource policy in error-message strings.

Update all exhaustive matches on `VmDriveError`.

## P8.7 Cell-boundary recovery

`VM::run_cell` already owns cell unwind.

Ensure recoverable resource termination:

1. captures any required diagnostic state;
2. unwinds frames/operands/open upvalues to the cell boundary;
3. leaves completed guest side effects intact;
4. leaves scheduler/fiber state coherent;
5. allows the next cell to run.

If one resource failure cannot satisfy this, mark the runtime session faulted instead of claiming recoverability.

## P8 tests

Mandatory:

### Infinite loop
A cell that never terminates naturally returns `BudgetExceeded`.

### Cancellation
A cancellation token interrupts an active guest loop at a safepoint.

### Allocation loop
Repeated legal allocations terminate under aggregate allocation budget.

### Nested/re-entrant drive
Budget is shared by nested `send_dynamic`/block/native re-entry rather than reset.

### Fibers
A fiber switch does not reset or bypass the active cell budget.

### Recovery
After a declared recoverable resource termination, a subsequent cell evaluates successfully.

### Fatal VM
Existing fatal `unreachable()` semantics remain terminal and distinct.

### Performance
Measure the dispatch-loop overhead of an inactive/unbounded execution-control check. The hot-path change must be benchmarked because `run_until_inner` is performance-critical.

---

# 15. P9 — Runtime worker, idempotency, and runtime versioning

Implement:

```text
archon/src/system/runtime_worker.rs
```

## P9.1 Dedicated worker

One OS thread owns one `InteractiveSession`/VM.

Use typed channel commands:

```rust
enum RuntimeCommand {
    Evaluate {
        request: EvaluateCellCommand,
        reply: Sender<...>,
    },
    Snapshot {
        limits: RuntimeSnapshotLimits,
        reply: Sender<...>,
    },
    Close {
        reply: Sender<...>,
    },
}
```

No request handler holds `&mut VM`.

## P9.2 Runtime version

Keep an internal monotonic `u64`.

Expose an opaque string key such as a host-generated version token; do not expose raw VM world version.

Rules:

```text
initial session -> R0

new request id + expected Rn == current
    -> admit
    -> execute exactly once
    -> publish R(n+1) regardless of success/failure/cancel/budget
    -> cache response by requestId

duplicate request id + identical request
    -> return cached response
    -> do not execute
    -> do not increment

duplicate request id + different payload
    -> 409 requestIdConflict

new request id + stale expected version
    -> 409 staleRuntime
    -> do not execute
    -> do not increment
```

## P9.3 Request result cache

Keep a bounded cache, e.g. last 256 request IDs per session.

Cache enough request fingerprint data to detect conflicting reuse.

Eviction of an old request means a retry after eviction cannot be safely treated as idempotent. The protocol/host should either:

- retain records for session lifetime within a bounded maximum accepted cell count; or
- reject requests beyond a bounded history window with an explicit “idempotency window expired” error.

Do not silently execute an ambiguous retry.

A simple C2 policy is to cap total cells/session and retain all request IDs for that capped session.

## P9.4 Faulted runtime lane

If the VM reaches `FatalVmFault` or another nonrecoverable host/runtime failure:

```text
runtime lane -> Faulted
```

Static browser/query world remains usable.

Further cell/runtime operations return a typed unavailable/faulted response.

Do not silently create a fresh VM under the same session/runtime identity namespace.

---

# 16. P10 — Implement non-dispatching runtime inspection

Implement:

```text
archon/src/system/runtime_projection.rs
```

The runtime worker calls this while it exclusively owns the VM.

## P10.1 Root set

Initial approved roots:

1. interactive session module globals;
2. globals of package modules actually materialized/initialized in this VM;
3. retained current/recent cell result references required by the workspace UI.

Do not include every heap object.

Do not expose compiler/runtime bookkeeping solely because GC roots it.

## P10.2 Deterministic traversal

Use breadth-first traversal.

Suggested ordering:

```text
modules by stable semantic module identity
globals by slot/name order
objects by first discovery
instance fields by physical slot order
```

Maintain a local visited set keyed by raw `ObjRef` while capturing.

The raw handles never leave the worker/host.

## P10.3 Runtime identity registry

Maintain per-session maps:

```rust
ObjRef   -> RuntimeIdentityKey
ClassId  -> RuntimeIdentityKey
```

and optional reverse maps for future object-specific APIs.

A key must remain stable for an object while it is alive.

Because `ObjRef` is generational and `Heap::try_get` returns `None` for stale handles, detect reclaimed entries and retain tombstones. Never reuse the browser key for a later object occupying a recycled arena slot.

## P10.4 Scalar projection

Project immediates without method sends.

Examples:

```text
nil       -> { type: "nil" }
Bool      -> bool
Int       -> exact decimal string
Float     -> finite JSON number where representable; specify non-finite policy explicitly
String    -> raw string storage, bounded/truncated
Symbol    -> interner-resolved symbol text
```

Do not call `Value::to_display_string`.

If a runtime value kind is not safely representable as a scalar, emit a reference or explicit `truncated/unsupportedRuntimeKind`.

## P10.5 Instance slots

For `Object::Instance(inst)`:

```rust
inst.class
inst.slots
```

are raw.

To map slot indexes to names:

1. walk `ClassObject::superclass` chain;
2. collect each class row's `field_slots`;
3. map physical offsets to interned names;
4. preserve slot order.

Do not call field getters.

Where the static identity registry contains the canonical field for that class/slot, attach `memberIdentityKey`.

If no exact canonical mapping exists, include the raw slot name but omit the member identity. Never guess by a leaf name across classes.

## P10.6 Runtime class snapshot

For each class actually reached/materialized, project:

```text
runtime identity
raw display name from ClassObject.name
metaclass runtime identity from ClassObject.class
optional superclass runtime identity
optional canonical static declaration identity
```

Build the static join before/while capturing:

```text
for static class declarations eligible in the session:
    VM::resolve_declaration_class(decl)
       -> ClassId
       -> map ClassId to DeclarationIdentityKey
```

Do not reverse-match `ClassObject.name`.

## P10.7 Loaded-class enumeration

Do not make `Heap::iter_objects` public.

If root traversal plus `VM::classes`/registries cannot provide complete “loaded classes” semantics for all runtime class kinds (including data/ADT behavior classes), add a **narrow VM inspection API**, for example:

```rust
pub fn visit_loaded_classes(
    &self,
    f: impl FnMut(ClassId, &ClassObject)
)
```

or an iterator returning class IDs.

That API exposes class registry facts, not arbitrary heap iteration.

## P10.8 Bounds

Start with configurable limits, not language semantics.

Planning defaults:

```text
objects                2,048
total slots           16,384
depth                     32
one string             16 KiB
serialized snapshot     8 MiB
```

Record truncation flags when reached.

## P10.9 Snapshot consistency

Capture the complete DTO while the runtime worker exclusively owns the VM.

Do not return borrowed heap references to the async HTTP layer.

After capture, JSON serialization can happen outside the mutable VM borrow.

## P10 tests

Required probes:

- object with getter that increments a counter: GET runtime leaves counter unchanged;
- object with `toString` side effect: GET runtime leaves side effect untouched;
- cyclic object graph terminates and preserves repeated-reference identity;
- inherited fields map to correct physical slots;
- same object has same runtime key across snapshots;
- GC-reclaimed object key is never reassigned;
- depth/object/slot/byte limits set truncation;
- static class link appears only when canonical declaration resolution succeeds;
- snapshot cannot race an executing cell.

---

# 17. P11 — Session manager and lifecycle

Implement:

```text
archon/src/system/session_manager.rs
```

## P11.1 Session creation stages

Do not start the runtime VM before the immutable static world has validated successfully.

Sequence:

```text
validate catalog/environment/root key
    ↓
compute production closure
    ↓
build/admit dependency artifacts as needed
    ↓
analyze source root -> PackageCompilerImage
    ↓
build static projection + identity registry
    ↓
publish snapshotVersion
    ↓
construct cold interactive/runtime worker
    ↓
publish session
```

If runtime construction fails, do not retain a half-created session.

## P11.2 No source initialization for browsing

Static session creation may:

```text
resolve
read source
parse
link
analyze
validate artifacts
project semantic presentation
```

It must not execute selected user package initializers merely to populate BrowserSnapshot.

The runtime worker may bootstrap the core/interactive module infrastructure necessary for an empty interactive session. Selected package initialization occurs only when normal explicit evaluation/import semantics require it.

## P11.3 Session limits

Configure:

```text
maximum active sessions
idle timeout
maximum cell source bytes
maximum accepted cells/session
runtime queue depth
runtime snapshot bounds
semantic query budgets
```

Reject before expensive work when a global/session limit has already been reached.

## P11.4 Expiry

Idle expiry only closes a session when no runtime command is active.

Closing releases:

```text
worker thread
VM
runtime identity tables
request result cache
static compiler image/snapshot
artifact handles
session DTO caches
```

Do not rely on browser unload as the cleanup mechanism.

---

# 18. P12 — Production asset and development integration

## P12.1 Production

`archon system` serves:

```text
/                         -> System SPA
/assets/...               -> built assets
/_telos/system/v1/...     -> JSON API
```

No Node process.

Document the packaging path for the built `apps/telos-system` bundle as part of Archon/toolchain installation.

## P12.2 Development

Use Vite:

```text
127.0.0.1:3001
```

with `server.proxy` for `/_telos/system/v1/`.

The backend explicitly allows that one development Origin only when started in development mode.

No wildcard CORS.

---

# 19. Rust protocol types in Archon

Do not manually construct arbitrary `serde_json::Value` in every handler.

Define strict serde DTOs in:

```text
archon/src/system/protocol.rs
```

Mirror the TypeScript contract.

Use enums with tagged serde representation for:

```text
query request
query response
cell outcome
runtime scalar
runtime value
API error
```

Centralize the conversion between internal identities and wire strings.

Add protocol fixture tests that serialize Rust DTOs to JSON and validate them with frontend Zod fixtures if practical. At minimum keep golden JSON fixtures consumed by both sides.

A future generated schema is optional; do not block C2 on code generation.

---

# 20. Suggested HTTP behavior

| Route | Success | Important non-success |
|---|---|---|
| `GET environments` | `EnvironmentCatalog` | security rejection, host failure |
| `POST sessions` | `SystemSession` | 400 malformed, 409 stale catalog, 422 invalid root, 429 session limit |
| `GET sessions/{id}/browser` | `BrowserSnapshot` | 404 unknown/expired session |
| `POST sessions/{id}/queries` | tagged query result | 409 stale snapshot, 400 invalid typed key, 404 session |
| `POST sessions/{id}/cells` | tagged cell result | 409 stale runtime/request-id conflict, 413 source too large, 429 queue/session limit |
| `GET sessions/{id}/runtime` | `RuntimeSnapshot` | 503 runtime faulted/unavailable, 404 session |
| `DELETE sessions/{id}` | 204 | define idempotent unknown-session behavior explicitly |

Semantic `unknown`/`blocked`/`budgetExceeded` are successful query transport responses, not generic HTTP 500 errors.

---

# 21. Detailed test architecture

## 21.1 Frontend contract tests

Add a minimal test runner only if needed; otherwise use schema fixture scripts.

Test:

```text
valid/invalid environment payload
single-root session payload
function/callable identity distinction
constant identity distinction
artifact product catalog
query snapshot precondition
cell requestId/runtime precondition
arbitrary large Int scalar
runtime truncation
structured API errors
```

## 21.2 `telos-semantic`

Add/extend API-surface integration tests for:

```text
class
metaclass
trait
data
type alias
module function
static constant
exact function selector identity
duplicate leaf names across modules
override
conformance
trait refinement/requirement/implementation
```

## 21.3 `telos-core`

Add focused toolchain analysis tests and VM execution-control tests.

The resource tests must use intentionally low budgets; do not make tests burn millions of instructions or allocate host-scale memory.

## 21.4 `telos-interactive`

Test structured cell lifecycle without stdout/stderr.

Capture stdout/stderr in one regression if necessary to prove the library itself stays silent.

## 21.5 Archon unit/integration

Suggested files:

```text
archon/tests/system_catalog.rs
archon/tests/system_security.rs
archon/tests/system_static.rs
archon/tests/system_queries.rs
archon/tests/system_cells.rs
archon/tests/system_runtime.rs
archon/tests/system_lifecycle.rs
```

Use real loopback HTTP for the hostile-request tests; helper-unit tests are not enough.

## 21.6 End-to-end fixture

Create a purpose-built test package/workspace containing:

- multiple modules;
- same leaf declaration names in different modules;
- class inheritance;
- class-side behavior;
- stored instance fields;
- trait/refinement/conformance;
- top-level function;
- static constant;
- source-free dependency;
- an initializer with an observable side effect;
- runtime object with getter/toString side effects;
- a cyclic object graph;
- an infinite-loop cell;
- an allocation-heavy cell.

Acceptance sequence:

```text
start host
GET environments
create session
GET browser
prove initializer has not run
run static queries
execute explicit cell
execute dependent second cell
GET runtime
prove inspector did not invoke getter/toString
retry first HTTP cell request with same requestId
prove it did not re-execute
run infinite cell -> bounded outcome
run next cell -> session still valid if termination declared recoverable
close session
prove worker/state reclaimed
```

---

# 22. Verification command matrix

Use the repository-pinned nightly:

```bash
cargo +nightly-2026-07-10 ...
```

Focused progression:

```bash
# Frontend
corepack pnpm --dir apps/telos-system typecheck
corepack pnpm --dir apps/telos-system build

# Semantic projection
cargo +nightly-2026-07-10 test -p telos-semantic --test semantic api_surface

# Artifact presentation where changed
cargo +nightly-2026-07-10 test -p telos-compiler-artifact --test presentation_test

# Core analysis/runtime
cargo +nightly-2026-07-10 test -p telos-core --lib
cargo +nightly-2026-07-10 test -p telos-core --test <new-system-analysis-test>
cargo +nightly-2026-07-10 test -p telos-core --test <new-execution-control-test>

# Shared interactive engine and REPL
cargo +nightly-2026-07-10 test -p telos-interactive
cargo +nightly-2026-07-10 test -p telos-repl

# Archon
cargo +nightly-2026-07-10 test -p archon --lib
cargo +nightly-2026-07-10 test -p archon --tests

# Changed-crate compile gate
cargo +nightly-2026-07-10 check \
  -p telos-semantic \
  -p telos-compiler-artifact \
  -p telos-core \
  -p telos-interactive \
  -p telos-repl \
  -p archon \
  --all-targets
```

Before C2 completion, run the repository's accepted broader verification lanes and record unrelated baseline failures separately. Do not claim a workspace pass from focused gates.

---

# 23. Performance measurements required before closure

C2 introduces a service process, retained semantic image, runtime worker, and a hot-path VM control check. Record measurements rather than guessing.

Measure at least:

| Measurement | Why |
|---|---|
| `archon system` cold startup | user-facing host startup |
| environment catalog latency | resolution overhead |
| session static-world creation | compiler-image cost |
| BrowserSnapshot projection time | static UI responsiveness |
| BrowserSnapshot JSON bytes | validates non-pagination assumption |
| Universe + medium package entity counts | scale baseline |
| semantic query latency | interactive query UX |
| inactive VM execution-control overhead | protects dispatch hot path |
| one cell fixed overhead | browser REPL responsiveness |
| runtime snapshot latency/bytes | inspector UX |
| host idle RSS | baseline |
| retained bytes per static session | session limit policy |
| retained bytes per live VM session | session limit policy |
| cleanup after close/expiry | leak detection |

If a complete BrowserSnapshot is practical, keep it. Do not preemptively introduce pagination.

---

# 24. Implementation sequence / patch ordering

The recommended commit sequence is deliberately narrow.

## Patch 1 — System contract correction

Modify:

```text
apps/telos-system/src/lib/system-api.ts
apps/telos-system/src/app.tsx
apps/telos-system/vite.config.ts
```

Land single-root session, identity distinctions, product catalog, version preconditions, typed runtime values, structured errors.

No Rust server yet.

## Patch 2 — Shared Archon project context

Modify/extract:

```text
archon/src/cli.rs
archon/src/project_session.rs
archon/src/lib.rs
```

No System HTTP yet. Existing commands must remain behaviorally identical.

## Patch 3 — Compiler analyze API

Modify:

```text
telos-core/src/modules/package_executable.rs
telos-core/src/toolchain/execute.rs
telos-core/src/toolchain/mod.rs
archon/src/build.rs
```

Add tests. No HTTP yet.

## Patch 4 — Semantic API-surface function/constant completion

Modify:

```text
telos-semantic/src/api_surface.rs
semantic tests
artifact presentation tests as needed
```

No Archon semantic reconstruction.

## Patch 5 — Archon System static host

Add:

```text
archon/src/system/{server,security,protocol,catalog,session_manager,static_world,static_projection,identity,query,limits,assets}.rs
```

Implement environments, sessions, browser, queries, close.

At this point C2 can record a **static-host milestone**, but not full completion.

## Patch 6 — `telos-interactive`

Add the crate and refactor `telos-repl`.

No browser cells enabled until parity tests pass.

## Patch 7 — VM execution control

Modify VM/error/runtime files with focused resource tests and hot-path measurement.

Do not combine this with HTTP/runtime-inspector code; it is a critical runtime change and deserves isolated review.

## Patch 8 — Runtime worker + cells

Add:

```text
archon/src/system/runtime_worker.rs
```

Enable bounded cells, runtime versions, request-id idempotency.

## Patch 9 — Runtime inspector

Add:

```text
archon/src/system/runtime_projection.rs
```

plus only the narrow VM read API proven necessary.

## Patch 10 — Security/lifecycle/e2e certification

Finish asset packaging, hostile HTTP probes, expiry, limits, end-to-end browser verification, performance report, and checkpoint evidence.

---

# 25. Review boundaries and “do not do this” rules

The implementer must stop rather than cross these boundaries casually.

| Temptation | Required response |
|---|---|
| expose `Heap::iter_objects` publicly for convenience | do not; add a narrow class/root inspection API if needed |
| expose `ObjRef`/`ClassId` as strings | do not; map through session-scoped runtime keys |
| use `ClassObject.name` to join static/runtime | do not; use `resolve_declaration_class` |
| derive class hierarchy in Archon | do not; use `ApiSurfaceProjection` |
| make missing relation edge mean false | do not unless owning product proves completeness |
| call `ValueExt::to_string_guarded` for runtime browser | do not; it sends user `toString` |
| parse stderr from `ReplSession::eval` | do not; extract structured interactive engine |
| timeout a VM by dropping/abandoning its thread | do not; add cooperative VM control |
| freeze a root artifact only to recover `SemanticSnapshot` | do not; add `analyze_package` |
| make System accept arbitrary package paths | do not; use Archon catalog identity |
| merge multiple roots by concatenating snapshots | do not; v1 is one root |
| widen semantic query budgets globally | do not; use bounded per-request budgets |
| turn the docs hand-written server into the execution host | do not; use maintained HTTP stack |
| enable wildcard CORS for Vite | do not; use dev proxy / exact dev origin |
| add a presentation-only pseudo-ID for module functions | do not; use canonical `CallableId`/stable callable |
| represent a static constant as `DeclarationId` | do not; use binding/static-constant identity |
| change Telos language semantics to make the browser easier | stop and open a separate language/runtime design task |

---

# 26. Explicit blockers that prevent honest C2 completion today

At the audited revision, the following are not optional polish; they are implementation prerequisites:

### Blocker A — compiler analysis return path

Archon cannot currently obtain the source root's `PackageCompilerImage` through the public validated toolchain API without following a path whose existing consumer discards the image.

**Resolution:** P3 `analyze_package`.

### Blocker B — frontend top-level entity identity mismatch

The System schema labels functions/constants as `BrowserDeclaration` but forces `DeclarationIdentityKey`.

Current compiler semantics give module functions canonical `CallableId` and static constants their own/binding identity.

**Resolution:** P0.2.

### Blocker C — artifact product discoverability

The query contract takes an opaque product identity but BrowserSnapshot publishes no product identities.

**Resolution:** P0.3 + P5.6.

### Blocker D — REPL is terminal-oriented

`ReplSession::eval` writes diagnostics and collapses errors to `Failed`.

**Resolution:** P7.

### Blocker E — no general safe guest execution stop

The VM has depth and specific allocation limits, but no verified general per-cell fuel/cancellation/aggregate allocation boundary.

**Resolution:** P8.

Until Blocker E closes, do not expose arbitrary live cell evaluation as production-ready.

---

# 27. Definition of done

`CLIT003.C2` may be marked complete only when all of the following are evidenced:

```text
[ ] archon system exists and binds loopback only
[ ] environment catalog is generated from real Archon resolution
[ ] only host-issued package keys are accepted
[ ] one selected root resolves to exact production closure
[ ] static world is a real PackageCompilerImage/SemanticSnapshot
[ ] browsing does not execute selected package initializers
[ ] classes/metaclasses/traits/functions/constants are canonically identified
[ ] API-surface relations map without host-side semantic reconstruction
[ ] artifact products are discoverable before query
[ ] semantic query outcomes preserve uncertainty/budget/cancellation
[ ] query requests enforce snapshot version
[ ] persistent interactive engine is presentation-neutral
[ ] cells enforce runtime version and request-id idempotency
[ ] VM cell execution is bounded and cancellable
[ ] allocation-heavy code is bounded
[ ] recoverable termination leaves the session usable
[ ] runtime inspection is root-reachable and bounded
[ ] runtime inspection performs zero user dispatch
[ ] runtime identities are opaque and stable for object lifetime
[ ] static/runtime class join uses canonical declaration resolution
[ ] session close/expiry reclaims worker and retained state
[ ] Host/Origin/browser-credential/body/path hostile tests pass
[ ] production assets are served without Node
[ ] frontend typecheck/build pass
[ ] changed Rust crates pass focused/package gates
[ ] end-to-end real-browser flow passes
[ ] performance/resource measurements are recorded
```

A completed static host with live cells still blocked should be recorded as a **partial C2 milestone**, not as C2 completion.

---

# 28. Immediate implementer instructions

Start with **Patch 1**, then **Patch 2**, then **Patch 3**. Do not begin by adding HTTP endpoints.

The first three implementation goals are:

```text
1. Make the wire contract semantically correct.
2. Make Archon's package/toolchain context reusable outside cli.rs.
3. Give Archon a canonical public way to obtain PackageCompilerImage.
```

Only then implement the static HTTP host.

Once the static host is focused-tested, extract the interactive engine and land VM execution control as separate reviewable changes. The runtime inspector comes after VM ownership is serialized, because its correctness depends on exclusive session-worker access.

If `next` moves during implementation, rebase/re-audit these exact seams before editing:

```text
apps/telos-system/src/lib/system-api.ts
archon/src/cli.rs
archon/src/build.rs
telos-core/src/toolchain/execute.rs
telos-core/src/modules/package_executable.rs
telos-semantic/src/api_surface.rs
telos-semantic/src/snapshot.rs
telos-semantic/src/module_functions.rs
telos-repl/src/repl.rs
telos-core/src/vm/dispatch.rs
telos-core/src/vm/api.rs
telos-core/src/error.rs
telos-core/src/heap/{module,instance,class,mod}.rs
telos-core/src/vm/associated.rs
```

The architecture should remain valid even if line numbers drift: Archon resolves and hosts; compiler products own static truth; a single worker owns live VM state; runtime inspection is passive; identities are canonical/opaque; execution is bounded before it is network-exposed.
