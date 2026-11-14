# CLIT003.C2 — Telos System Host Backend Implementation and Verification Plan

---
id: CLIT003.C2.P1
category: CLIT
program: CLIT003
checkpoint: CLIT003.C2
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
starting_baseline: 5709f8183ee071c0a2b71e6e1ee3ad7e6d60bb9b
---

# CLIT003.C2 — Backend Implementation Plan

## 1. Objective

Implement the real local host for `apps/telos-system`, preserving the established separation between Archon package authority, compiler-owned semantic facts, persistent VM state and browser presentation.

The implementation is staged so that static browsing becomes independently provable before runtime execution is enabled.

C2 is complete only after all phases pass their acceptance gates.

## 2. Starting condition

At the planning baseline:

```text
next = 5709f8183ee071c0a2b71e6e1ee3ad7e6d60bb9b
```

the frontend exists, the API schemas exist, no compatible server exists, and C2 remains deferred.

No implementation phase may mark C2 active until the checkpoint owner records this plan, the authorized baseline and which core modifications are permitted.

## 3. Phase ledger

| Phase | Purpose | Primary ownership | Authorization dependency |
|---|---|---|---|
| P0 | Reconcile wire contract and record C2 plan | `apps/telos-system`, docs | none |
| P1 | Build secure Archon host shell and environment catalog | `archon` | none |
| P2 | Expose canonical compiler analysis and implement static session/browser/query | `telos-core`, `archon` | core API authorization |
| P3 | Extract shared structured interactive session | new `telos-interactive`, `telos-repl` | code-movement authorization |
| P4 | Add bounded/cancellable runtime execution | `telos-core` VM | material runtime authorization |
| P5 | Implement runtime inspector and runtime identities | `archon`, possibly narrow core read APIs | conditional |
| P6 | End-to-end, security, lifecycle and performance certification | cross-layer | previous phases accepted |

## 4. P0 — Contract reconciliation

### Objective

Correct the frontend contract before there is a production host implementation to preserve.

### Files

```text
apps/telos-system/src/lib/system-api.ts
apps/telos-system/src/app.tsx
apps/telos-system/src/** tests where added

docs/implementation/CLIT003-telos-system-browser/PROGRAM.md
docs/implementation/CLIT003-telos-system-browser/STATUS.md
docs/implementation/CLIT003-telos-system-browser/C2-local-system-host/*
```

### Required changes

The frontend changes package selection from arbitrary multiple roots to one root package.

The session schema gains static/runtime versions.

Artifact products become discoverable.

Semantic query requests gain `expectedSnapshotVersion`.

Cell requests gain `requestId` and `expectedRuntimeVersion`.

Cell results and runtime slots share a typed runtime-value representation.

Runtime snapshots gain explicit truncation state.

HTTP error handling gains a structured error envelope.

The UI must stop offering a free-text artifact product identity and instead select from the host catalog.

### P0 acceptance

| Gate | Required proof |
|---|---|
| frontend type safety | `apps/telos-system` typecheck passes |
| frontend build | production build passes |
| unavailable host | disconnected state still contains no fabricated data |
| package selection | UI can select only one root |
| product query | product identity comes only from published catalog |
| cell request | generated request ID and expected runtime version are present |
| runtime rendering | typed scalar/reference/truncated values render without assuming arbitrary JSON |

P0 does not claim live integration.

## 5. P1 — Archon host shell

### Objective

Create the local serving/security/session-manager boundary without requiring semantic or VM changes.

### Files

```text
archon/Cargo.toml
archon/src/cli.rs
archon/src/lib.rs

archon/src/system/mod.rs
archon/src/system/server.rs
archon/src/system/security.rs
archon/src/system/catalog.rs
archon/src/system/session_manager.rs
archon/src/system/protocol.rs
archon/src/system/limits.rs
```

### CLI

Add:

```text
archon system
```

with options approximately covering:

```text
manifest/project selection
toolchain selection
port
open/no-open
idle timeout
maximum sessions
development frontend origin where explicitly enabled
```

Do not expose a general non-loopback bind option in the initial command.

### Environment catalog

Use the same discovery/resolution machinery as existing Archon operations.

Publish workspace/standalone roots as opaque selectable package keys.

Do not expose path dependencies as independently selectable roots unless they are actual roots under Archon's project/workspace model.

Generate a random catalog generation and key namespace per host process.

### Server

Use a maintained HTTP library.

Set up API-first routing and built System assets.

Implement security middleware before business handlers.

At P1, `GET environments` should be real. Session creation may return an explicit not-yet-supported response until P2 rather than constructing fake state.

### P1 focused tests

| Test | Proof |
|---|---|
| bind interface | server accepts loopback and does not listen on wildcard |
| Host | mismatched Host rejected |
| Origin | hostile mutation Origin rejected |
| credential | API unavailable without host browser credential |
| static traversal | encoded traversal does not leave asset root |
| API fallback | unknown API path never returns SPA HTML |
| catalog identity | browser keys cannot be used across server generations |
| closure authority | server maps a selected root to Archon's exact graph node |

## 6. P2 — Canonical static world

### Objective

Make Environment, Browser and Queries operate against real compiler/artifact authority without executing user packages.

### P2.A — Public compiler analysis API

Introduce the smallest public `telos-core` consumer operation that produces `PackageCompilerImage` from an already validated `ResolvedBuildPlan`.

Expected ownership:

```text
telos-core/src/toolchain/
telos-core/src/modules/package_image.rs
```

Do not expose `ResolvedPackageRoot` internals merely because Archon needs a snapshot.

Prefer a plan-level API whose precondition is already the compiler's validated authority type.

### P2.B — Static world construction

Archon resolves and prepares the production closure.

Dependency packages may be built/admitted as artifacts using existing Archon/compiler workflows.

The selected source root is analyzed through the new compiler API.

Construct `StaticSessionWorld`.

Generate one host `snapshotVersion`.

No VM user package initialization is permitted in this phase.

### P2.C — Static identity registry

Build indexes directly from stable/canonical identities.

The registry must distinguish:

```text
package
module
declaration
synthetic metaclass presentation entity
member
artifact product
```

Member keys retain exact selector, dispatch side and local semantic identity.

### P2.D — Browser projection

Use:

```rust
telos_semantic::api_surface::build_api_surface(...)
```

as the primary graph producer.

Map canonical relationships rather than recomputing inheritance or conformance.

Use semantic signature/type products to fill the richer System member DTO.

Audit and prove coverage for module functions/constants before claiming those `BrowserDeclarationKind`s.

### P2.E — Artifact products

Build the per-package advertised artifact product registry only from validated products.

The product-inspection endpoint receives only a key from this registry.

Bound decoded/serialized output.

### P2.F — Semantic queries

Implement declaration/member lookup from canonical indexes.

Implement relation/conformance queries against semantic authority.

Preserve semantic terminal states.

Never turn absence from a partial product into `known false`.

### P2 focused acceptance

| Gate | Required proof |
|---|---|
| no user execution | package with observable initializer can be browsed without initializer running |
| exact closure | browser packages equal Archon production closure plus defined toolchain contribution |
| identity collision | same declaration leaf name in two modules remains distinct |
| metaclass graph | System edges equal canonical API-surface metaclass edges |
| override | member override identities retain exact members |
| conformance | complete conformance reports known result |
| uncertain proof | unknown/blocked/budget states survive mapping |
| dependency artifact | source-free dependency contributes stable presentation/semantic facts where available |
| stale query | wrong snapshot version returns 409 rather than querying another world |
| product discovery | every accepted artifact product key was previously advertised |
| no artifact shortcut | source root does not have to freeze/reopen `.telosc` merely to obtain its snapshot |

P2 may be accepted independently as the static System Browser slice.

## 7. P3 — Structured interactive session

### Objective

Separate persistent interactive evaluation semantics from terminal presentation.

### New crate

Add:

```text
telos-interactive/
    Cargo.toml
    src/lib.rs
    src/session.rs
    src/cell.rs
    src/diagnostic.rs
```

The exact layout may be refined.

### Migration

Move/refactor the state currently conceptually owned by `ReplSession`:

```text
VM
interactive module
ModuleExecutionContext
cell ordering/history
expression-vs-statement handling
dependency processing
compile/run cell lifecycle
```

The new library returns structured results.

It never calls `eprint!`, `eprintln!` or terminal renderers.

`telos-repl` becomes one presentation frontend over this library.

Its current value echo semantics may continue to use `toString`, because that is an explicit terminal REPL behavior. The System host does not reuse that presentation path.

### Structured outcome

The Rust-side API should distinguish at least:

```text
Succeeded(Value)
SucceededUnit
ParseFailure(typed diagnostics)
DependencyFailure(typed diagnostics)
CompileFailure(typed diagnostics)
RuntimeFailure(typed diagnostics)
Cancelled(typed diagnostics)
BudgetExceeded(typed diagnostics)
FatalHostFault
```

The exact enum hierarchy may group these states, but no typed cause may be lost merely to produce the System DTO.

### P3 acceptance

| Gate | Required proof |
|---|---|
| REPL parity | existing REPL persistent-cell behavior remains unchanged |
| no library I/O | interactive library can evaluate with captured structured result and no stdout/stderr |
| parse diagnostic | code/severity/range available structurally |
| compile diagnostic | code/severity/range available structurally |
| runtime diagnostic | typed runtime failure available structurally |
| value path | successful expression returns raw `Value`, not rendered string |
| history | failure semantics and previous-state behavior match accepted REPL rules |

## 8. P4 — VM execution control

### Objective

Make explicit browser execution bounded and cancellable.

This is the principal runtime authorization gate.

### Core design

Add one embedding execution-control mechanism rather than System-specific checks.

The VM interpreter must charge guest execution.

Long-running native operations must poll/charge appropriately.

Cancellation must unwind to a stable cell boundary.

Allocation limits must prevent repeated legal allocations from consuming unbounded host memory.

### Outcome ownership

Resource termination must produce typed causes so `telos-interactive` can map:

```text
fuel exhaustion        → BudgetExceeded
allocation exhaustion  → BudgetExceeded
deadline               → BudgetExceeded or explicitly specified timeout budget
external cancellation  → Cancelled
```

Do not stringify these inside the VM.

### State hygiene

After any recoverable cell termination, the VM must satisfy the same cell-boundary hygiene required after an ordinary runtime exception:

```text
no leaked frames
no leaked transient operands
scheduler/fiber state valid
module globals preserve completed side effects
next cell may execute
```

If a given resource fault cannot preserve session integrity, it must fault the session instead of pretending recoverability.

### P4 acceptance

| Gate | Required proof |
|---|---|
| infinite loop | bounded outcome; worker returns |
| recursion | accepted call-depth/resource outcome |
| allocation loop | bounded before host-memory exhaustion |
| cancellation | active guest observes cancellation at safe point |
| side effects | mutations completed before termination obey defined semantics |
| next cell | session remains usable after every declared recoverable termination |
| fatal case | nonrecoverable VM fault marks runtime lane faulted |

P4 is not complete if tests merely stop waiting while a worker remains stuck.

## 9. P5 — Runtime inspection and identity

### Objective

Implement `GET runtime` without executing user code.

### Runtime worker

Archon's session manager starts one worker for the session's mutable VM.

All evaluate/inspect/close operations go through that worker.

### Runtime identity registry

Assign monotonically generated or random opaque runtime keys.

Do not encode heap handles in them.

Maintain identity across successive snapshots for still-live objects/classes.

Never reuse an expired key.

### Root traversal

Use the root set defined by the protocol spec.

Inspect raw `Value`, instance storage and class metadata.

Use `Heap::try_get` or the corresponding safe access path to detect stale handles.

### Class enumeration

If current APIs are insufficient to list loaded classes without private heap enumeration, add a narrow read-only VM/class registry iterator.

Do not make `Heap::iter_objects` public for the browser.

### Static class join

Populate the runtime `ClassId → DeclarationIdentityKey` map through exact `resolve_declaration_class`.

Do not reverse-match names.

### P5 acceptance

| Gate | Required proof |
|---|---|
| no dispatch | getter and `toString` side-effect probes remain untouched during runtime GET |
| identity stability | same live object has same key over multiple snapshots |
| no identity reuse | reclaimed handle cannot cause a new object to inherit prior browser ID |
| cycles | cyclic graphs terminate and preserve reference identity |
| truncation | limit exhaustion appears in DTO |
| own slots | raw stored values are shown, computed properties are not |
| class join | static link exists only through canonical declaration→class resolution |
| concurrency | runtime snapshot never observes VM while a cell mutates it |

## 10. P6 — End-to-end certification

### Objective

Prove the actual application rather than isolated Rust components.

### End-to-end scenario

The acceptance scenario uses a real package with:

```text
multiple modules
class inheritance
class-side members
traits/conformance
stored fields
at least one source-free dependency
a package initializer whose execution can be observed
persistent cell state
a cell-created cyclic object graph
a getter/toString side-effect probe
a nonterminating cell
```

The browser must navigate its real compiler data.

A static browser request must not trigger the initializer.

An explicit cell may initialize/use runtime modules according to normal Telos semantics.

The runtime inspector must then show the resulting state without additional sends.

### Security certification

Execute actual HTTP hostile probes against the live loopback server.

Do not accept unit tests of helper predicates as complete proof for Host/Origin/path handling.

### Resource certification

Measure:

```text
host idle memory
one cold session memory
incremental memory/session
browser snapshot bytes
runtime snapshot bytes
static projection latency
semantic query latency
cell overhead
cleanup after close/expiry
```

Record the results in the C2 checkpoint.

## 11. Recommended file ownership

| Concern | Owning files/crate |
|---|---|
| browser schema amendments | `apps/telos-system/src/lib/system-api.ts` |
| UI contract adaptation | `apps/telos-system/src/app.tsx` and components |
| CLI command | `archon/src/cli.rs` |
| host/security/session manager | `archon/src/system/*` |
| package graph | existing `archon/src/graph.rs`, no duplicate |
| package compiler analysis API | `telos-core` toolchain/module compilation owner |
| static semantic authority | existing `telos-semantic::SemanticSnapshot` |
| static API graph | existing `telos-semantic::api_surface` |
| interactive evaluator | new `telos-interactive` |
| terminal rendering | `telos-repl` |
| execution limits/cancellation | `telos-core` VM |
| runtime DTO projection | `archon/src/system/runtime_projection.rs` |
| generic heap/VM representation | `telos-core`, unchanged unless a narrow read API is required |

## 12. Changes that must not occur in Archon

Archon must not acquire code that:

```text
walks Telos AST to rediscover inheritance
computes trait conformance
formats strings then reparses them as identities
guesses field/member ownership
performs generic type reasoning
manually reconstructs metaclass semantics
duplicates the compiler's dependency linker
reimplements VM method dispatch
```

Archon is an authority coordinator and adapter, not a compiler.

## 13. Verification command policy

Each phase runs focused owner tests first.

Broad workspace suites are not required to begin a phase and must not be used as the only evidence for a focused architectural property.

Before C2 final completion, however, every changed crate must receive its normal package-level verification plus the relevant registered integration lanes.

The checkpoint must distinguish:

```text
focused pass
package pass
workspace/broad pass
baseline-blocked failures
not run
```

No unrun suite is implied by a focused pass.

## 14. Escalation matrix

| Finding during implementation | Action |
|---|---|
| source-backed snapshot still requires freezing artifact | stop; compiler API boundary is wrong |
| dependency facts cannot be queried canonically from the session world | specify missing semantic composition rather than host merge |
| module loading cannot be staged without executing initializers | escalate runtime/module-loader ownership |
| runtime object slot layout is not safely readable | request narrow VM inspection API |
| class enumeration requires all-heap exposure | add class-specific read API instead |
| cancellation cannot unwind safely | keep live cells disabled |
| memory cannot be bounded | keep live cells disabled |
| structured runtime diagnostics unavailable | repair typed diagnostics before HTTP mapping |
| frontend requires generic type-tree navigation | design a separate portable type-graph extension |
| full BrowserSnapshot exceeds practical measured limits | amend protocol with measured pagination design |

## 15. Completion criteria

`CLIT003.C2` may move to `COMPLETE / IMPLEMENTED` only when:

```text
real Archon environment catalog works
real static browser snapshot works
semantic/artifact queries work
static browsing is proven non-executing
structured persistent cells work
guest execution is bounded and cancellable
runtime inspection is raw/non-dispatching
identity/version invariants are tested
session lifecycle is bounded
loopback security probes pass
actual apps/telos-system flow passes end to end
```

If P2 is finished while P3–P6 remain blocked, record it as a partial static-host milestone under C2. Do not mark the checkpoint complete.

## 16. Immediate next action

The next authorized implementation action is P0, not server coding.

Record the planning packet and baseline, amend the frontend wire contract, then obtain explicit authorization for the two principal core lanes:

```text
canonical PackageCompilerImage analysis access
VM execution-control/resource-budget support
```

Only after those boundaries are accepted should C2 move from `DEFERRED` to active implementation.