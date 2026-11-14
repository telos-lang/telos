# CLIT003.C2 — Telos System Host: Backend Requirements and Architecture Specification

---
id: CLIT003.C2
category: CLIT
program: CLIT003
checkpoint: CLIT003.C2
kind: architecture-specification
document_status: PROPOSED
checkpoint_status: DEFERRED
completion: NOT_STARTED
verification: UNVERIFIED
baseline: 5709f8183ee071c0a2b71e6e1ee3ad7e6d60bb9b
---

# CLIT003.C2 — Telos System Host Backend Architecture

## 1. Purpose

`CLIT003.C2` integrates `apps/telos-system` with a real local Telos host. The host supplies validated package environments, immutable compiler-owned browsing facts, bounded semantic queries, explicit persistent cell evaluation, and read-only runtime inspection.

The checkpoint closes the complete browser flow, but implementation is intentionally staged. Static package browsing and semantic queries must become operational before live evaluation is accepted. Live evaluation is accepted only after the VM exposes a bounded and cancellable execution contract suitable for an embedded local service.

The backend is not a second semantic implementation. It is an orchestration and projection layer over existing authorities.

The controlling ownership rule is:

```text
Archon
    owns environment and package authority

telos-semantic / compiler products
    own static semantic truth

Telos VM
    owns live runtime truth

System host
    owns sessions, identity translation, HTTP/security,
    versioning, resource policy, and DTO projection

apps/telos-system
    owns presentation and interaction
```

## 2. Repository baseline

The planning baseline is `next` at:

```text
5709f8183ee071c0a2b71e6e1ee3ad7e6d60bb9b
```

`CLIT003.C1` remains `COMPLETE / IMPLEMENTED / FOCUSED_TESTED`. `CLIT003.C2` remains `DEFERRED / NOT_STARTED / UNVERIFIED`.

The following facts were reverified at this baseline.

| Area | Verified repository fact | Architectural implication |
|---|---|---|
| Browser contract | `apps/telos-system/src/lib/system-api.ts` uses strict Zod objects under `/_telos/system/v1/` | Host output must exactly match a coordinated versioned contract |
| Package ownership | `archon` owns discovery, dependency resolution, workspaces, registry/path provenance and `ResolvedPackageGraph` | Environment/session composition belongs in Archon |
| Package closure | `ResolvedPackageGraph::production_closure(&[NodeId])` computes deterministic production closure | Browser never computes dependency closure |
| Compiler plan | `ResolvedBuildPlan` has one explicit root package | Initial C2 must not pretend arbitrary multi-root compilation is already one semantic world |
| Compiler image | `PackageCompilerImage` publicly retains `Arc<SemanticSnapshot>` | Correct static authority already exists |
| Compiler access gap | resolved-root capture uses crate-private `ResolvedPackageRoot` / `capture_from_resolved_root` | C2 requires a narrow public compiler-analysis consumer API |
| Static presentation | `telos-semantic::api_surface::build_api_surface` produces portable symbols, signatures, references and relationships from `SemanticSnapshot` | System Browser should adapt this projection rather than rebuild class/member graphs |
| Metaclass presentation | `ApiSurfaceProjection` already derives metaclass symbols and parallel metaclass relations from canonical class facts | Host must not manufacture a separate semantic metaclass hierarchy |
| Semantic queries | `SemanticSnapshot` retains hierarchy, surfaces, signatures, traits, conformance and explicit relation outcomes | Static query endpoint needs no independent type engine |
| REPL persistence | `ReplSession` retains a VM, module, execution context and cell history | Persistent cell semantics have an existing implementation precedent |
| REPL embedding gap | `ReplSession::eval` returns `Value / Unit / Failed` and still writes failures to stderr | Browser execution needs a structured interactive-session API below terminal rendering |
| REPL value display | `ValueExt::to_string_guarded` deliberately sends `toString` | System inspection must never use it |
| Runtime class mapping | `VM::resolve_declaration_class(&DeclarationId)` is public | Static declaration to runtime class joining can be canonical |
| Heap enumeration | `Heap::iter_objects` is crate-private | C2 must not define runtime inspection as “dump the entire heap” |
| Runtime limits | VM has specific allocation caps such as `Bytes`, but no verified general cell fuel/cancellation/global heap budget | Safe browser evaluation requires runtime execution-control work |

## 3. Acceptance objective

C2 is accepted only when a real local user can perform this complete flow:

```text
archon system
    ↓
same-origin System app opens
    ↓
host publishes validated environment
    ↓
user selects one root package
    ↓
host computes exact production closure
    ↓
session created without executing user package initializers
    ↓
browser shows compiler/artifact package facts
    ↓
semantic queries preserve canonical outcomes
    ↓
explicit cell request executes in persistent session
    ↓
subsequent cells observe prior state
    ↓
runtime inspector shows raw session state without dispatch
    ↓
session closes and resources are reclaimed
```

C2 is not accepted merely because HTTP routes exist or the frontend can display responses.

## 4. Host process decision

The host command shall be owned by Archon:

```text
archon system
```

The initial implementation should live under:

```text
archon/src/system/
    mod.rs
    server.rs
    security.rs
    catalog.rs
    session_manager.rs
    static_world.rs
    static_projection.rs
    runtime_worker.rs
    runtime_projection.rs
    identity.rs
    protocol.rs
    limits.rs
```

`telos-cli` is not the correct owner because its toolchain boundary intentionally consumes already-resolved package authority. It does not own workspace discovery, package selection or dependency resolution.

`telos-semantic` and VM internals must not acquire HTTP concepts.

### 4.1 HTTP implementation

The host must use a maintained HTTP implementation rather than extend the current small documentation-server parser into a code-executing service.

The recommended implementation is an `axum`/Tokio server instantiated only by the `system` command. Archon's ordinary commands need not become async. The command can construct a runtime locally and execute the System server inside it.

Mutable VMs remain owned by dedicated blocking session workers. HTTP tasks communicate with those workers through typed channels; async request execution never implies concurrent VM access.

## 5. Shared interactive execution owner

Archon should not depend directly on terminal-oriented REPL behavior, and it must not copy `ReplSession`.

Introduce a small shared library crate:

```text
telos-interactive
```

with ownership approximately:

```text
telos-interactive
    persistent VM/session module
    ordered cell execution
    structured cell outcomes
    cell-source history
    package authority passed in by caller
    no terminal rendering
    no HTTP
    no Archon package resolution
```

Then:

```text
telos-repl
    depends on telos-interactive
    renders structured diagnostics
    performs terminal value echo with toString where REPL semantics require it

archon system
    depends on telos-interactive
    maps structured outcomes to System DTOs
    never performs display dispatch during passive inspection
```

This avoids making Archon depend on `reedline`, terminal styling and other REPL frontend dependencies, while ensuring the terminal REPL and System Browser do not develop divergent cell semantics.

If adding a crate is rejected, the fallback is to split `telos-repl` into a dependency-light library feature and terminal feature. Copying the evaluator into Archon is not an acceptable fallback.

## 6. Environment model

One invocation of `archon system` establishes one environment catalog generation from the project/workspace and toolchain selected by Archon.

Conceptually:

```text
SystemEnvironment
    catalog generation
    resolved package graph
    active toolchain
    canonical Universe authority
    selectable workspace/root packages
```

Package identities exposed to the browser are opaque catalog-scoped locators. They are not filesystem paths, package names or `NodeId` values.

The host retains:

```text
PackageIdentityKey
    → catalog generation
    → exact ResolvedPackageGraph NodeId
    → exact package identity/provenance
```

A stale key from another catalog generation is rejected.

## 7. Initial package-selection contract

C2 v1 shall select exactly one root package.

The current frontend accepts an array of package keys, but the compiler plan has one explicit root and there is no established proof that independently compiled roots may be merged into one semantic snapshot.

The protocol shall therefore be amended from:

```ts
packageIdentityKeys: PackageIdentityKey[]
```

to conceptually:

```ts
rootPackageIdentityKey: PackageIdentityKey
```

Session authority is:

```text
selected root
    +
ResolvedPackageGraph::production_closure(root)
    +
canonical toolchain Universe
```

Multi-root browser sessions are deferred until a canonical semantic workspace producer can publish them as one coherent world. The HTTP adapter must never concatenate unrelated `SemanticSnapshot`s and call the result one snapshot.

## 8. Universe authority

Universe is implicit toolchain authority.

It is not a browser-selectable path and must not be replaceable through an API request.

Where appropriate, Universe appears in the Browser snapshot as a package contributing canonical declarations and relations. Its identity derives from the selected toolchain authority, not from the user package graph.

## 9. Static session world

Session creation constructs an immutable static world before allowing live evaluation.

Recommended internal representation:

```rust
struct StaticSessionWorld {
    environment_id: EnvironmentId,
    root_package: PackageIdentityKey,
    closure: ResolvedClosure,
    snapshot_version: SnapshotVersion,

    root_image: Arc<PackageCompilerImage>,
    semantic_snapshot: Arc<SemanticSnapshot>,

    package_authorities: Vec<PackageStaticAuthority>,
    api_projection: SystemStaticProjection,

    identities: StaticIdentityRegistry,
    artifact_products: ArtifactProductRegistry,
}
```

The exact Rust names are not normative. The ownership boundaries are.

### 9.1 Static browsing does not execute packages

Construction may resolve, parse, link, semantically analyze, validate artifacts and build presentation products.

It must not run module initializers, getters, methods or arbitrary Telos code.

Runtime initialization is a separate stage.

## 10. Required compiler analysis API

`PackageCompilerImage` already contains the desired static product:

```rust
pub snapshot: Arc<SemanticSnapshot>
```

but resolved-root capture is internal to `telos-core`.

C2 requires a narrow public operation conceptually equivalent to:

```rust
pub fn analyze_package(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<PackageCompilerImage, PlanExecutionError>;
```

The final name may differ.

This API must use the same validated plan and canonical analysis path used by ordinary compiler execution. It must not freeze an artifact merely to communicate the semantic snapshot back to Archon.

Required properties are:

```text
validated authority in
canonical PackageCompilerImage out
no module execution
no duplicate source resolution in Archon
no temporary artifact round trip
no browser-specific semantic logic in telos-core
```

This is a mandatory authorization point because it changes `telos-core`.

## 11. Static Browser projection

`telos-semantic::api_surface::build_api_surface` is the primary existing presentation producer.

The host should project its entities into System keys and enrich them with canonical semantic products where the System DTO needs facts not carried directly by `ApiSurfaceProjection`.

Relationship mapping is:

| Canonical presentation relation | System relation |
|---|---|
| `Contains` | `contains` |
| declaration `Inherits` | `classInheritance` |
| metaclass `Inherits` | `metaclassInheritance` |
| `MetaclassOf` | `metaclassOf` |
| `InstanceOf` | `instanceOf` |
| `Subtypes` | `properSubtype` |
| `ConformsTo` | `traitConformance` |
| `Refines` | `traitRefinement` |
| `Requires` | `traitRequirement` |
| `Implements` | `traitImplementation` |
| `Overrides` | `memberOverride` |

The adapter must classify the relation from canonical entity kinds and the published relationship kind. It must not infer relation meaning from display names.

## 12. Declaration and member semantics

A System `BrowserMember` represents an effective member of a declaration surface.

It does not claim to enumerate every source callable body.

Canonical callable identity remains the full semantic identity:

```text
target owner
dispatch side
exact selector
local callable disambiguator where applicable
```

The accepted implementation may originate from a primary declaration, inherent `impl`, conformance witness or another compiler-supported source. That provenance does not change the target-owned effective member identity.

If the browser later needs to navigate from an effective member to its exact implementation source, add a distinct implementation/provenance DTO. Do not overload `memberIdentityKey`.

## 13. Identity registry

Static browser keys are opaque host handles over canonical identities.

The host should retain typed maps rather than one untyped string map:

```text
PackageIdentityKey      ↔ ResolvedPackageIdentity
ModuleIdentityKey       ↔ canonical stable module identity
DeclarationIdentityKey  ↔ declaration or synthetic presentation identity
MemberIdentityKey       ↔ canonical effective member identity
ArtifactProductKey      ↔ validated package artifact product
```

Synthetic metaclass presentation identities must remain distinct from ordinary declaration identity internally even if both are exposed through the browser's declaration navigation surface.

A display name, source path, `TypeId`, `ClassId`, `ObjRef`, interner number or local semantic store ID is never sufficient identity authority.

## 14. Artifact-backed dependencies

Validated dependency artifacts may contribute static browsing data through their canonical semantic and presentation products.

The preferred world is:

```text
source root
    → PackageCompilerImage / SemanticSnapshot

artifact dependencies
    → validated imported semantic authority
    → validated PRESENTATION where available

Universe
    → canonical loaded Universe authority
```

`QueryImageV4` is not a declaration catalog.

Where an artifact lacks a required product, the host reports the corresponding information as unavailable. It must not reconstruct missing compiler truth from strings or source-like artifact text.

## 15. Static query ownership

`POST sessions/{id}/queries` operates only on the immutable static world.

A static query must never require the runtime worker.

The host maps opaque keys to canonical identities, asks the existing semantic/product owner, and maps the resulting epistemic state.

The following distinctions are mandatory:

```text
known true
known false
unknown
unavailable
blocked
cancelled
budget exceeded
```

Only `known false` is a negative semantic fact.

Invalid or stale API keys are protocol errors, not semantic `unknown`.

## 16. Snapshot version

`snapshotVersion` is host-issued and opaque.

For C2 v1 the static world is immutable for the life of the session. Therefore:

```text
session creation → snapshotVersion S

GET browser       → S
semantic query    → S
cell execution    → S unchanged
runtime changes   → do not alter S
```

Future source reload or static reanalysis must publish a new version rather than silently mutate facts under the existing identifier.

`SnapshotId`, `TypeStoreId`, pointer addresses and semantic generation internals must not be exposed as the wire value.

## 17. Browser snapshot size

C2 initially uses one complete `BrowserSnapshot`.

Pagination must not be introduced merely as speculative architecture.

Before acceptance, measure at least the canonical Universe plus a representative medium project and record:

```text
declaration count
member count
relation count
serialized JSON bytes
projection latency
serialization latency
browser parse latency
```

If those measurements demonstrate an actual problem, amend the contract with evidence. Otherwise retain the simpler complete snapshot.

## 18. Runtime world

Each session owns one mutable runtime worker.

Conceptually:

```rust
struct RuntimeWorker {
    interactive: InteractiveSession,
    runtime_version: RuntimeVersion,
    runtime_ids: RuntimeIdentityRegistry,
    recent_cell_requests: CellRequestCache,
}
```

The worker owns the VM exclusively.

No HTTP request handler directly locks and mutates the VM.

Commands are serialized:

```text
EvaluateCell
InspectRuntime
Close
```

Static queries may proceed concurrently because they operate on immutable state.

## 19. Cold runtime state

Session creation may initialize the VM, canonical Universe runtime facilities and the synthetic interactive module, but it must not execute selected user package initializers merely to make the browser appear populated.

The selected package closure is made available as validated import/runtime authority.

User package initialization occurs only through an explicit evaluation path that semantically requires it.

If the current loader cannot prepare this authority without executing user initialization, C2 must stop and escalate rather than weaken the invariant.

## 20. Runtime inspection scope

The runtime endpoint is a bounded reachability view, not a raw heap dump.

The root set is defined as live values reachable from browser-approved session roots, initially:

```text
interactive session module globals
already loaded/initialized package-module globals belonging to the session
explicit cell result references retained by the session
```

Traversal follows raw storage references.

It never invokes:

```text
getters
methods
toString
custom iteration
serialization hooks
user-defined reflection hooks
```

Internal VM objects not admitted to the public runtime view are either represented only as opaque references or omitted with explicit truncation/unavailability semantics.

## 21. Runtime class/static declaration join

The host builds class links canonically.

For each static class declaration eligible for runtime matching:

```text
DeclarationId
    → VM::resolve_declaration_class
    → ClassId
    → RuntimeIdentityKey
```

The reverse session map allows `RuntimeClass.declarationIdentityKey` to be supplied where a real canonical match exists.

Name equality is never used as identity evidence.

## 22. Runtime identities

Runtime identities are session-scoped host handles.

They must not expose `ObjRef`, `ClassId`, SlotMap indexes, pointer addresses or generational arena encoding.

One live object receives one runtime key for the remainder of the session.

A reclaimed object key is never reused for another object.

The identity registry may retain stale handle tombstones so a later lookup fails explicitly instead of aliasing a newly allocated object.

## 23. Runtime inspection consistency

The runtime worker must copy a complete bounded DTO snapshot while it has exclusive VM ownership.

Serialization to JSON occurs after the VM has been released back to the worker loop.

Runtime inspection may not hold borrowed heap references while cell execution resumes.

## 24. Hard runtime prerequisites

A browser-accessible code execution service requires stronger resource guarantees than the terminal REPL currently provides.

C2 live evaluation requires a general VM execution-control contract covering at least:

| Resource | Requirement |
|---|---|
| guest computation | instruction/fuel budget |
| cancellation | cooperative cancellation observed at VM safe points |
| wall time | deadline converted into a cooperative termination reason |
| allocations | bounded runtime heap growth or equivalent session memory budget |
| call depth | existing/current limit retained and integrated |
| source input | host request/source byte limit |
| collection-specific allocations | existing object caps retained |
| session count | host-level global bound |

A wall-clock timeout that simply abandons the worker thread is not sufficient.

Rust cannot safely terminate arbitrary guest execution by killing a thread while preserving the session VM.

This is a material `telos-core` prerequisite and therefore an explicit authorization gate.

## 25. Static coverage audit required before implementation

`ApiSurfaceProjection` is the default projection authority, but C2 must prove its current coverage against every `BrowserDeclarationKind` and `BrowserMemberKind`.

In particular, module functions and constants must be checked against the current source-index/API-surface implementation rather than assumed from enum variants.

Any missing semantic product is fixed at the owning semantic/presentation layer or marked unsupported. The HTTP layer must not reconstruct it independently.

## 26. Non-goals

C2 does not create a remote multi-user service, database, background job queue, distributed session protocol or browser-owned type model.

It does not make runtime classes mutable through the browser.

It does not expose raw heap enumeration.

It does not treat runtime class identity as static generic-type evidence.

It does not redesign the Telos language.

It does not replace `apps/telos-docs`.

## 27. Stop and escalation conditions

Implementation must stop and return to architecture review if completion requires any of the following without an already-approved owning change:

| Trigger | Required response |
|---|---|
| changing GC/root semantics merely for browser inspection | escalate to runtime owner |
| exposing heap handles as API identity | reject design |
| reconstructing semantic truth in Archon | escalate to semantic owner |
| executing package initializers for static browsing | reject implementation |
| merging unrelated semantic snapshots | stop and design a canonical workspace product |
| parsing rendered diagnostics to recover structured facts | stop and expose typed diagnostic data |
| implementing cancellation by abandoning a running VM thread | reject implementation |
| introducing a runtime reflection send/getter path | reject implementation |
| expanding VM language semantics | separate language/runtime program |
| needing generated-artifact edits as an architectural shortcut | reject shortcut |

## 28. Architecture acceptance

This architecture is accepted when the implementation plan can assign every operation to an existing or explicitly approved owner, and the only required core changes are narrow consumer/embedding APIs or runtime resource-control facilities rather than new semantic authority.

`CLIT003.C2` remains deferred until that authorization is recorded.