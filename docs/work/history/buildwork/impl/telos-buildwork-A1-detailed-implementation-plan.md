# Telos Buildwork — A1 Architecture Closure Detailed Implementation Plan

**Status:** execution plan for A1 architecture closure and current-spec adoption  
**Repository:** `telos-lang/telos`  
**Planning baseline:** `main` at `c578b21e24ac1d19e81bfd741ac7f99decf219b0`  
**Planning date:** 2026-11-07  
**Input requirements:** `telos-buildwork-A1-requirements-analysis.md`  
**Predecessor:** A0 — Buildwork implementation-baseline rebase  
**Primary architectural subjects:** `DispatchWorld`; conditional static-contract certification  
**Primary downstream consumers:** B3 reification/descriptors; B6 surfaces; B7 typed dispatch/route sets; B8 methods/families/reflection; B9 interception/proxies  
**Execution policy:** specification-first, evidence-producing, architecture-gated, no production semantic cutover in A1

---

# 1. Purpose

A1 closes the two cross-cutting architecture problems that would otherwise force later Buildwork phases to invent incompatible semantics:

1. **Behavior-world coherence.** Telos needs one immutable, coherently captured behavior universe for each live send, with atomic validated publication, explicit lifetime/GC ownership, frozen-versus-live callable semantics, and world-safe caches.
2. **Conditional static/runtime soundness.** Telos needs a sound bridge between a member advertised from a static receiver type and behavior selected from the receiver's exact runtime specialization. Static availability must be justified by a uniform contract over every admissible exact receiver, while runtime selection remains exact-receiver-relative.

A1 is successful when these two systems are fully specified, assigned to current normative owners, proven compatible with current runtime/compiler architecture, and exposed to downstream phases through frozen interface contracts.

A1 is **not** the phase that performs the final runtime cutover to `DispatchWorld`, implements reified descriptors, implements `T::Surface`, or implements route sets. Those implementations belong to later phases. A1 may use targeted prototypes and probes to prove architecture, but production semantic source changes outside current specification/adoption infrastructure are not part of the completion criteria.

---

# 2. Definition of A1 success

A1 is complete only when all of the following are true:

```text
one semantic definition of a DispatchWorld
+
one send-boundary world-capture rule
+
one publication/compatibility contract
+
one complete GC/lifetime contract
+
one frozen/live callable matrix
+
one conditional certification judgment
+
one exact-runtime guard contract
+
one static/Dynamic/reflection agreement law
+
one miss/error classification
+
one stable certificate/dependency contract
+
one current-spec owner for every concept
+
one verified downstream interface to B3/B6/B7
```

No downstream implementer should need to answer any of these questions independently:

- What behavior state does one send observe?
- Can a send switch to a newer world halfway through lookup?
- What survives publication?
- What roots an old world while a send is active?
- When is a conditional member statically available?
- What does `Unknown` proof mean?
- Does static receiver annotation affect the runtime selected body?
- What does a false conditional guard mean?
- Which changes make a live publication incompatible with loaded code?
- What artifact identity represents a conditional certificate?
- Which reflection query reports a static certified surface versus exact effective behavior?

If any of those remain open, A1 is not closed.

---

# 3. A1 boundaries

## 3.1 In scope

A1 performs:

- A0 intake and revision pinning;
- semantic ownership assignment;
- current-spec adoption design and edits;
- `DispatchWorld` semantic contract;
- publication, staging, compatibility, and safe-point contract;
- VM ownership/GC/lease architecture;
- frozen/live callable semantics;
- world-sensitive cache laws;
- conditional-contract certification semantics;
- proof-result algebra and proof-fragment boundaries;
- fallback/override/open-domain rules;
- certificate identity/dependency architecture;
- runtime conditional guard contract;
- exact runtime specialization interface contract;
- typed/Dynamic/reflection agreement;
- miss/`TypeError`/dNU classification;
- architecture probes required to decide representation questions;
- architecture verification matrix;
- downstream interface contracts and handoffs.

## 3.2 Out of scope

A1 does not merge the final implementation of:

- `Any / Object / Value / Data / SumData`;
- `intrinsic type` / full `Never` implementation;
- canonical public descriptor data structures;
- descriptor interning cutover;
- selector-as-data migration;
- `Variant`/sum structural reflection implementation;
- `T::Surface`, protocols, selector rows, `Accepts` implementation;
- route-set source syntax;
- route-arm runtime selection;
- Dynamic set-level `G`;
- compositional Hash key witnesses;
- proxy synthesis/finality runtime;
- generated proxy exact descriptors;
- complete method/family reflection redesign;
- `From` termination/no-raise/effect proof;
- `Proto` / `Live`.

## 3.3 Allowed code activity in A1

A1 may perform **bounded architecture probes** when documentation inspection cannot settle a representation question.

Allowed examples:

- throwaway Rust model of world ownership/lease shape;
- unit-sized prototype of GC root enumeration over staged/current/in-flight worlds;
- instrumentation to discover current installation/initializer order;
- compiler-only prototype of a `Proven/Refuted/Unknown` conditional judgment;
- artifact serialization spike using stable identities already present.

Such probes must be:

- clearly marked non-production;
- isolated from the final semantic source path;
- either removed before A1 closure or retained under an explicit `probes/`/evidence location;
- incapable of silently changing current Telos semantics.

A1 completion never depends on claiming a probe is production-ready.

---

# 4. Required predecessor state

A1 should consume the A0 outputs rather than reconstructing the whole Buildwork program.

Before A1 begins normative edits, verify that A0 has supplied, or independently recreate only if missing:

```text
frozen repository SHA
Buildwork decision/supersession ledger
current-spec ownership map
runtime/compiler seam inventory
open-blocker classification
baseline verification status
program dependency DAG
```

The most important A0 outputs for A1 are:

- active BW-149 and BW-151 semantics;
- confirmation that BW-151 supersedes older static-evidence-only proposal assumptions;
- the current `docs/specs` ownership map;
- the current mutable class-map / `world_version` dispatch seam;
- existing conditional semantic/lowering/runtime products;
- artifact portability/invalidation seams.

If A0 has not been executed, A1 may perform a minimal intake pass, but must record that the global Buildwork rebase remains unverified. A1 must not silently present itself as a substitute for A0.

---

# 5. Current baseline facts to preserve

At the planning baseline, the following source facts are important:

## 5.1 Current runtime behavior authority

`telos-core/src/heap/class.rs` stores executable behavior directly in:

```rust
ClassObject.methods
ClassObject.rest_methods
ClassObject.base_names
```

Exact lookup walks these live class rows.

`VM.world_version` is a global cache-invalidation generation incremented when methods are added/replaced.

This is a useful invalidation mechanism but not an immutable behavior snapshot.

## 5.2 Current method installation seam

`telos-core/src/vm/dispatch.rs::install_method_binding` validates installation and then mutates the target class's exact/rest indexes.

Native/bootstrap paths also mutate class method maps and bump `world_version`.

Any future world architecture must converge these paths on one publication authority.

## 5.3 Current GC behavior

Current roots trace VM/fiber/control/reactor/runtime state, while class-held method maps keep current methods reachable through heap object tracing.

A staged or superseded world containing `ObjRef`s is not rooted merely because a Rust `Rc`/`Arc` owns the Rust world structure.

## 5.4 Current conditional semantic products

Current semantic infrastructure already contains:

```text
ConditionalDispatchSelection
ConditionalSelectedCallCapability
InherentImplDomain
InherentImplApplicability
receiver_effective_conditional_members(...)
```

The existing architecture already attempts to choose semantic conditional behavior before runtime and lower proof-bearing information.

This is important reusable infrastructure.

However:

- `ConditionalDispatchSelection` is a selected-call product, not a proof that one contract is safe over every exact subtype of a broader static receiver;
- `receiver_effective_conditional_members` is documented as a presentation/editor projection and drops terminal candidates;
- current `objects/impl.md` bases conditional availability on static proof evidence;
- Buildwork BW-151 requires the stronger uniform-contract judgment.

A1 must extend/reframe these seams, not relabel them as if they already satisfy BW-151.

## 5.5 Existing exact/live callable semantics

Current specs already provide good architectural anchors:

```text
BoundMethod
    exact captured Method, stable across later mutation

Family
    live selector capability, resolves current behavior at activation

MethodFamily
    immutable reflective snapshot
```

A1 should preserve this distinction and integrate it with world capture.

## 5.6 Current runtime type evidence

The runtime already has:

```text
RuntimeTypeRecipe
RuntimeTypeEnvironmentId
RuntimeConformanceEnvironmentId
RuntimeConformanceSlot
```

and frame/block transport for type/conformance environments.

A1 should treat this as a design seam for exact-runtime evidence and lowered guard inputs, not invent a second runtime solver.

---

# 6. A1 workstream map

A1 consists of five coordinated workstreams.

| Workstream | Name | Purpose |
|---|---|---|
| **W0** | Intake and authority | Freeze inputs, assign owners, prepare adoption map |
| **W1** | Dispatch-world closure | Define semantic world, publication, GC, compatibility, caches |
| **W2** | Conditional-certification closure | Define uniform proof, certificate, guard, diagnostics |
| **W3** | Cross-system adoption | Integrate reflection, artifacts, callables, failure semantics |
| **W4** | Verification and handoff | Probes, consistency audit, acceptance gates, B-stage contracts |

The critical dependency is:

```text
W0
├── W1
└── W2
     \ /
      X  cross-contract closure
      |
     W3
      |
     W4
```

W1 and W2 can progress in parallel after ownership is frozen, but their cross-contract cannot close until both are mature.

---

# 7. Recommended A1 repository layout

Use the implementation-program root established by A0. If A0 has not selected a path, use:

```text
docs/implementation/BUILDWORK-UPGRADE/A1-architecture-closure/
├── CHECKPOINT.md
├── PLAN.md
├── DECISIONS.md
├── WORLD-CONTRACT.md
├── CONDITIONAL-CERTIFICATION.md
├── SPEC-ADOPTION-MAP.md
├── RUNTIME-SEAM-MAP.md
├── VERIFICATION-MATRIX.md
├── DOWNSTREAM-INTERFACES.md
├── PROBE-RESULTS.md
├── evidence/
│   ├── source-inventory.md
│   ├── world-installation-paths.md
│   ├── gc-root-ledger.md
│   ├── conditional-product-ledger.md
│   ├── artifact-identity-ledger.md
│   └── verification/
├── probes/
│   ├── world-lifetime/
│   ├── publication-order/
│   └── conditional-proof/
└── handoffs/
    ├── B3-reification.md
    ├── B6-surfaces.md
    └── B7-dispatch.md
```

Do not overwrite the historical `docs/implementation/BUILDWORK-P0/C1-architecture/` evidence. Link it as predecessor evidence.

---

# 8. Phase A1.00 — Intake, baseline pin, and checkpoint creation

## Goal

Create an A1 checkpoint that cannot drift from the source/buildwork baseline.

## Tasks

### A1.00.1 — Pin revision and worktree state

Record:

```bash
git rev-parse HEAD
git branch --show-current
git status --short
git submodule status  # if applicable
rustc -Vv
cargo -V
```

Record environment variables that alter Universe/artifact/test behavior.

Do not stash/reset unrelated work.

### A1.00.2 — Confirm Buildwork decision head

Verify that the active Buildwork decision ledger includes at least:

```text
BW-149 WORLD-*
BW-151 COND-*
BW-153 FIN-*
BW-155 MTH-BIND-EXACT
BW-156 INT-SITE-ARM
BW-158 REIFY-ID / relation lifetime
BW-166 route relation budget
BW-169 admitted route descriptors
BW-171..174 SumData / Enum amendments
```

Record any newer decisions and reconcile them before proceeding.

### A1.00.3 — Register predecessor documents

At minimum:

- A0 checkpoint/execution plan;
- A1 requirements analysis;
- historical P0 requirements;
- historical P0 implementation plan;
- P0 architecture checkpoint;
- dispatch-world amendment;
- conditional-dispatch amendment.

### A1.00.4 — Create A1 decision ledger

Each decision row:

```text
ID
question
status
selected answer
rationale
rejected alternatives
Buildwork authority
current-spec owner
source seam
downstream consumers
verification
```

Initial required IDs:

```text
A1.D-W1 publication transaction boundary
A1.D-W2 staged initializer visibility
A1.D-W3 world root/lease representation
A1.D-W4 publication compatibility floor
A1.D-W5 current-spec ownership split
A1.D-C1 certification judgment
A1.D-C2 supported proof subset
A1.D-C3 open-domain proof strategy
A1.D-C4 fallback/override composition
A1.D-C5 stable certificate dependencies
A1.D-X1 reflection split
```

## Exit gate A1.G0

Pass when:

- SHA and worktree are recorded;
- active Buildwork decisions are reconciled;
- historical inputs are linked, not rewritten;
- all A1 blocking decisions have ledger entries;
- no implementation claim is based on an unverified historical path.

---

# 9. Phase A1.01 — Semantic ownership and adoption skeleton

## Goal

Assign one current normative owner to every A1 concept before writing normative prose.

## Tasks

### A1.01.1 — Build ownership matrix

Start with:

| Concept | Primary owner | VM/secondary owner |
|---|---|---|
| live-send world capture | `docs/spec/lang/dispatch/README.md` | VM execution model |
| exact/rest resolution semantics | `callables/dispatch.md` | world runtime representation |
| conditional inherent availability | `docs/spec/lang/objects/impl.md` | generic constraints |
| proof result and constraint evidence | `docs/spec/lang/typing/generic-constraints.md` | type relation specs |
| exact runtime specialization evidence | `docs/spec/lang/reflection/runtime-typing.md` + type-test/type-value owners | VM typing runtime |
| BoundMethod stability | `docs/specs/callables/bound-methods.md` | runtime callable objects |
| live Family | `docs/specs/callables/families.md` | dispatch |
| MethodFamily snapshot | `docs/specs/callables/reflection.md` | runtime snapshot storage |
| world ownership/GC/publication | `docs/spec/arch/vm/execution.md` or dedicated VM world spec | dispatch cross-reference |
| artifact proof portability | `docs/spec/toolchain/builds-artifacts-and-caches.md` | compiler-artifact specs |
| viewer-relative reflection | runtime/callable reflection owners | future surfaces owner |

### A1.01.2 — Resolve surfaces ownership

A1 does not implement B6, but it must settle the normative home for the eventual:

```text
T::Surface
Protocol
Responds
Understands
Accepts
CallKey
conditional certified surface
```

Recommended decision:

> Create one canonical current specification for surfaces/protocols before B6; A1 only defines the conditional-certification contract that this owner must later consume.

If a new spec is not created in A1, record a mandatory B6 pre-gate and nominate the temporary primary owner for certification semantics.

### A1.01.3 — Separate language semantics from VM mechanism

For every world rule, place:

```text
observable meaning
    → callables/dispatch.md

lifetime/rooting/publication mechanics
    → vm/vm-execution-model.md or dedicated VM spec
```

Do not put GC implementation details into the language-level send contract.

### A1.01.4 — Add proposed adoption locations

`SPEC-ADOPTION-MAP.md` should identify exact section targets, for example:

```text
objects/impl.md
    Conditional Implementations
    replace static-evidence-only availability invariant

callables/dispatch.md
    add DispatchWorld capture/coherence section

callables/families.md
    live activation world semantics

callables/bound-methods.md
    cross-reference exact frozen entry vs live body sends

callables/reflection.md
    world/snapshot provenance

typing/runtime-reflection.md
    world reconciliation and exact runtime specialization evidence

generic-constraints.md
    conditional certification proof result

vm/vm-execution-model.md
    world ownership/publication/root lifetime

toolchain/builds-artifacts-and-caches.md
    stable certificate dependency persistence
```

## Exit gate A1.G1

Pass when each A1 concept has one named primary owner, and no two current specs are planned to define competing full semantics.

---

# 10. Phase A1.02 — DispatchWorld semantic contract

## Goal

Define the observable semantics of behavior worlds independently of the Rust representation.

## Deliverable

`WORLD-CONTRACT.md`, semantic sections first.

## Tasks

### A1.02.1 — Define behavior world contents

Specify that one world coherently determines all behavior-sensitive decisions that can vary through publication.

The contract must include or abstractly own:

```text
exact method bindings
rest method bindings
effective inherited behavior
conditional contribution metadata
route entries/arms once B7 exists
trait-provided executable behavior
finality affecting dispatch/proxies
selector/base-name secondary indexes
behavior-sensitive reflection inputs
behavior-sensitive proxy policy
compatibility metadata
```

### A1.02.2 — Define published-world immutability

Add a hard invariant:

```text
published W is immutable
```

Any update produces W'.

No send-visible map is mutated in place after publication.

### A1.02.3 — Define send-boundary capture

Specify one capture point:

```text
evaluate receiver/arguments as required
begin behavioral activation
capture current DispatchWorld W
use W for every behavior-sensitive phase of this send
```

Make the exact capture boundary consistent with existing evaluation-order semantics.

### A1.02.4 — Define one-world phase list

The following must use W:

- receiver class behavior lookup;
- exact selector lookup;
- rest fallback;
- conditional guard applicability;
- generic route inference when it depends on behavior;
- route selection;
- world-sensitive access/finality;
- proxy target policy;
- relevant reflection invoked as part of dispatch;
- lookup/selection cache verdicts;
- terminal miss determination.

### A1.02.5 — Define nested-send freshness

Specify:

```text
outer send → W1
nested ordinary send → captures current world independently
```

No frame-wide pinning by default.

### A1.02.6 — Define frozen/live matrix

Normatively freeze:

| Value/operation | World semantics |
|---|---|
| ordinary send | live, captures current world |
| live `Family` activation | live |
| `Proceed` | live on each invocation |
| `forward(to)` | live |
| proxy target send | live |
| exact `Method` | frozen exact entry |
| `BoundMethod` | frozen exact entry + stored receiver |
| `MethodFamily` | frozen snapshot |
| `BoundMethodFamily` | frozen snapshot |
| ordinary sends inside frozen Method body | live |

### A1.02.7 — Define proxy shape principle

Record now, for B9:

```text
proxy exposed shape
    fixed at creation

target behavior
    live at invocation
```

Publication cannot silently widen an existing proxy's exposed stub shape.

### A1.02.8 — Define world identity semantics

Specify:

- runtime-scoped world identity;
- optional monotonic generation;
- world ID is not portable semantic identity;
- generation is a cache/publication aid, not the world itself.

## Exit gate A1.G2

Pass when the behavior observed by every live/frozen callable category is unambiguous without referring to Rust field layout.

---

# 11. Phase A1.03 — Current runtime installation and publication-path audit

## Goal

Determine every source path that currently creates or mutates executable behavior, and identify the logical publication boundaries that A1 must replace.

## Deliverable

`evidence/world-installation-paths.md`.

## Audit targets

At minimum inspect:

```text
telos-core/src/vm/dispatch.rs
telos-core/src/vm/send.rs
telos-core/src/heap/class.rs
telos-core/src/vm/bootstrap.rs
telos-core/src/native/install.rs
telos-core/src/universe/
telos-core/src/primitive/
telos-core/src/compiler/
telos-core/src/modules/
telos-modules/
```

Search for:

```text
add_method
add_rest_method
install_method_binding
world_version
note_method_installed
FinalizeClass
VariantMethod
Method bytecode handling
native method installation
defineMethod / reflective installation
base_names
sacred_pristine
```

## Tasks

### A1.03.1 — Build installation call graph

For each path record:

```text
origin
semantic unit being installed
validation before mutation
exact map mutation
rest map mutation
secondary index mutation
world_version bump
sacred/finality mutation
possible allocation
possible GC
possible user-code re-entry
possible failure after partial mutation
```

### A1.03.2 — Identify bootstrap exception paths

Bootstrap may use an unpublished builder.

Classify each primordial/native installation as:

```text
safe to fold into initial W0 builder
requires ordinary publication authority
special-case currently unavoidable
```

The preferred end state is no permanent special publication authority.

### A1.03.3 — Trace module/class/impl initialization order

Determine when:

- class object allocated;
- class body methods installed;
- static initializers execute;
- `impl` contributions link/install;
- module initialization executes;
- class finalization/base-name indexing occurs;
- generated/native behavior installs.

Do not decide transaction scope until this order is evidenced.

### A1.03.4 — Identify re-entrant installation paths

Record whether behavior installation may happen while Telos code is already executing.

This affects safe-point and candidate visibility.

## Exit gate

The source inventory is complete enough that no known executable behavior mutation path can bypass the future world publisher unnoticed.

---

# 12. Phase A1.04 — Publication transaction and initializer-visibility decision

## Goal

Close A1.D-W1 and A1.D-W2.

This is a semantic/runtime architecture decision, not just a data-structure choice.

## Tasks

### A1.04.1 — Enumerate candidate transaction models

At minimum compare:

#### Model A — individual declaration publication

Each method/impl contribution publishes immediately as one validated W'.

Pros:

- closest to current visibility timing;
- simple incremental change model.

Cons:

- cannot atomically publish a coherent multi-arm route set or module behavior group;
- initializers may observe partial logical updates.

#### Model B — class/module behavior batch

One source/link unit stages all behavior contributions and publishes atomically.

Pros:

- strong coherence;
- natural route-set/link validation boundary.

Cons:

- may change initializer visibility relative to current Telos;
- requires identifying complete batch before execution.

#### Model C — explicit loader transaction

Loader/linker constructs a candidate transaction with a declared set of contributions; transaction size may be class, module, artifact, REPL update, etc.

Pros:

- general;
- can model bootstrap and later dynamic/dev updates.

Cons:

- requires explicit lifecycle and staged-view rules.

Recommended target: **Model C**, with well-defined transaction construction per loader path.

### A1.04.2 — Enumerate initializer visibility models

Compare:

```text
I1: initializer sees previous W only
I2: initializer sees staged candidate W'
I3: initializer sees a restricted staged prefix
```

Reject I3 unless there is a compelling language rule: partial staged visibility is difficult to reason about and undermines atomicity.

Recommended conservative v1 hypothesis:

> Initializer sends observe the current published world W unless the loader explicitly enters a staged-world execution scope with specified semantics. Publication never becomes globally visible until validation succeeds.

Do not ratify this if it breaks required source semantics; prove with real initialization examples.

### A1.04.3 — Define side-effect rule

Specify:

> Candidate behavior rollback does not imply rollback of arbitrary external/user side effects executed during initialization.

If the selected model allows user code before publication, document the failure semantics.

### A1.04.4 — Define safe publication point

Publication must occur at a point where:

- no reader can observe a half-swapped authority;
- GC sees either rooted candidate/current state coherently;
- no borrow of the old mutable method maps can be invalidated;
- re-entrant code cannot interleave the commit.

Current Telos only assumes fiber atomicity; A1 need not design multi-threaded behavior publication.

### A1.04.5 — Record migration implications

If A1 changes current initializer visibility, record:

- source compatibility;
- bootstrap impact;
- REPL/dev behavior;
- required migration diagnostics/documentation.

## Architecture probe A1.P-W1 — installation/initializer chronology

If source inspection cannot answer visibility ordering, instrument a temporary branch to log:

```text
allocate class
install method
run initializer
install impl
finalize indexes
send during initializer
```

The probe result is evidence only.

## Exit gate A1.G3

Pass when the publication unit, initializer visibility, side-effect behavior, and safe publication point are explicit.

---

# 13. Phase A1.05 — DispatchWorld ownership and GC/lifetime architecture

## Goal

Close A1.D-W3 with a representation contract that can be implemented safely in B7.

## Deliverable

`WORLD-CONTRACT.md` runtime-lifetime section plus `evidence/gc-root-ledger.md`.

## Tasks

### A1.05.1 — Define logical runtime objects

The architecture should name at least:

```text
DispatchWorld
DispatchWorldId
CurrentWorld
StagedWorld
WorldLease / ActiveWorldReference
WorldPublisher / transaction
```

The Rust representation may differ.

### A1.05.2 — Choose lease representation strategy

Evaluate two practical designs.

#### Option R1 — ref-counted world object in active send state

```rust
Arc/Rc<DispatchWorld>
```

stored or borrowed by send/activation context.

Benefits:

- simple world lifetime;
- direct immutable access.

Cost:

- may enlarge/copy active runtime state;
- Arc/Rc lifetime does not automatically root contained `ObjRef`s.

#### Option R2 — VM-owned world registry + compact ID/lease token

```text
DispatchWorldId
VM.worlds[Id] -> world object
active lease count / active IDs
```

Benefits:

- compact frame/send state;
- explicit root enumeration;
- easy world retirement accounting.

Cost:

- registry lifecycle complexity;
- extra lookup unless optimized.

Recommended default for detailed design: **VM-owned registry plus compact world handle/lease**, because current frames are intentionally compact and GC root enumeration already belongs to VM-owned registries. Do not finalize without a small representation/cost probe.

### A1.05.3 — Define root sets

At every GC safepoint, trace heap handles reachable from:

```text
current published world
staged candidate world
all active/in-flight world leases
frozen callable values that directly retain Methods
frozen snapshots that directly retain Methods
```

A world no longer reachable from any category is reclaimable.

### A1.05.4 — Define send lease lifetime

Acquire before first world-sensitive lookup.

Release only after the send no longer needs world-owned behavior metadata.

The implementation design must account for sends that:

- activate a new frame;
- fail before frame activation;
- enter native code;
- re-enter Telos;
- raise/unwind;
- suspend/resume if applicable.

### A1.05.5 — Define fiber behavior

If an in-flight operation can suspend while retaining W:

```text
parked fiber state
    must retain W or equivalent lease
```

If the VM guarantees a world-sensitive send selection completes before suspension is possible, document that narrower lifetime and prove it from execution structure.

### A1.05.6 — Define native re-entry behavior

Outer native/Telos activation retaining W cannot be invalidated by a nested call that publishes or observes W'.

Nested send captures independently.

### A1.05.7 — Define frozen callable rooting

A frozen exact Method/BoundMethod may root only its Method/receiver rather than W if all necessary lexical/super/metadata semantics are self-contained.

Record which metadata the Method itself must retain.

### A1.05.8 — Define retirement

A superseded world retires when:

```text
not current
not staged
no active lease
no snapshot requiring world-owned state
no debug/reflection handle requiring world object
```

Do not retain every historical world forever.

## Architecture probe A1.P-W2 — root/lease model

Build a minimal runtime-independent model or test-only VM experiment:

```text
W1 current
send leases W1
publish W2
force GC
W1 Method remains reachable
release send
force GC
W1-only Method can die
```

The probe must demonstrate the required root lifecycle, not benchmark final performance.

## Exit gate A1.G4

Pass when every `ObjRef` reachable only through a current/candidate/old world has a complete root/lifetime story across success, error, GC, re-entry, and fiber lifecycle.

---

# 14. Phase A1.06 — Publication compatibility architecture

## Goal

Close A1.D-W4 and define how loaded code constrains future behavior publication.

## Deliverable

`WORLD-CONTRACT.md` compatibility section and `artifact-identity-ledger.md`.

## Tasks

### A1.06.1 — Define compatibility obligation classes

At minimum:

```text
selector coverage
exact/rest precedence
argument acceptance
result compatibility
conditional certification dependencies
route-set coverage/coherence
access assumptions
finality/direct binding
proxy transformation finality
negative lookup/direct-optimization assumptions
```

### A1.06.2 — Define dependency record

A loaded executable unit that depends on behavior should expose stable dependency anchors, conceptually:

```text
BehaviorDependency {
    owner / receiver domain
    selector or route-family anchor
    required contract fingerprint
    conditional certificate anchor?
    finality/direct-binding requirement?
    viewer/access context?
    semantic dependency fingerprint(s)
}
```

Do not freeze this exact Rust shape in A1 unless required.

### A1.06.3 — Define compatibility result

Use a fail-closed algebra:

```text
Compatible
Incompatible(reason)
Unknown(reason)
```

Publication rule:

```text
Compatible → may publish
Incompatible → reject or recompile/relink affected units
Unknown → reject or recompile/relink affected units
```

### A1.06.4 — Define first implementation floor

A precise dependency-aware validator may be expensive to build initially.

A1 may authorize a conservative first B7 implementation:

> if a candidate changes any behavior key intersecting loaded dependency scopes and preservation cannot be proven, reject publication.

Do not authorize “publish and invalidate caches” as a substitute for contract compatibility.

### A1.06.5 — Define relation to incremental artifacts

When recompilation is available:

```text
candidate change
→ invalidate affected semantic/artifact dependencies
→ rebuild/reprove
→ validate
→ publish
```

No portable artifact may carry a runtime world ID as compatibility evidence.

### A1.06.6 — Define behavior addition semantics

Explicitly test/add rules for:

- new exact selector;
- new rest method;
- new conditional contribution;
- new override;
- new route arm;
- finality change.

Adding behavior is not presumed compatible.

## Exit gate

A later B7 implementer can build a conservative compatible publisher without inventing the meaning of compatibility.

---

# 15. Phase A1.07 — Conditional certification semantic judgment

## Goal

Close A1.D-C1, D-C3, and D-C4 at the semantic level.

## Deliverable

`CONDITIONAL-CERTIFICATION.md`.

## Tasks

### A1.07.1 — Define judgment notation

Use one canonical judgment, e.g.:

```text
Γ ; V ⊢ T certifies Sel : C
```

where:

- `Γ` is the canonical semantic environment;
- `V` is viewer/access authority where relevant;
- `T` is the static receiver domain;
- `Sel` is the selector/entry;
- `C` is the advertised callable contract.

Meaning:

```text
for every admissible exact runtime receiver S <: T,
the effective entry selected under a compatible published world
satisfies C
```

The exact notation can differ; the concept must be unique.

### A1.07.2 — Define admissible exact receiver domain

Specify how the certifier interprets:

- exact nominal type;
- applied generic type;
- covariant generic;
- invariant generic;
- exact variant;
- inheritable class;
- sealed/closed family;
- protocol/existential receiver when later applicable;
- `Never` and enclosing types such as `Option<Never>`.

### A1.07.3 — Define contract structure

For one entry, `C` includes:

```text
selector identity
generic binder shape/bounds
argument acceptance
result type
access/viewer condition where semantically relevant
route coherence/coverage when multi-arm
finality only if relied on
```

### A1.07.4 — Define universal coverage algorithm abstractly

Certification must establish that every admissible exact `S` has an effective entry satisfying C.

The proof may come from:

```text
one universally applicable conditional contribution
one unconditional/inherited fallback
partition of the domain across compatible contributions
closed exact-domain enumeration
publication-enforced open-domain invariant
```

### A1.07.5 — Define override composition

For every possible effective override:

```text
arguments accepted by C
    must remain accepted

effective result
    <: C.result

generic bounds
    equivalent/compatible as required

access
    not narrower than certified contract
```

### A1.07.6 — Define fallback coverage

A fallback may prove coverage for the region where a conditional specialization is false.

It does not select the fallback when specialization is true.

### A1.07.7 — Define open-domain strategy

Recommended architecture:

> Open-domain certification is allowed only when current proof plus future publication compatibility guarantees that a later exact specialization/override cannot invalidate C without recompilation/rejection.

This connects A1-C to A1-W rather than requiring enumeration of all future classes.

### A1.07.8 — Define `Option<Never>` law

Record an explicit test law:

```text
Never has no values
does not imply
F<Never> has no values
```

`Option<Never>::None` is a valid exact receiver and participates in coverage.

## Exit gate A1.G5

Pass when the certification judgment, receiver domain, fallback/override rules, and open-domain future-publication rule are complete.

---

# 16. Phase A1.08 — Certification proof algebra and supported fragment

## Goal

Close A1.D-C2 without turning A1 into a new general theorem prover.

## Tasks

### A1.08.1 — Define result states

Required public/internal minimum:

```text
Proven
Refuted
Unknown(reason)
```

Preserve richer terminal reasons where existing semantic infrastructure already carries them.

### A1.08.2 — Map existing solver outcomes

Audit current canonical APIs for:

```text
subtype proof
equivalence
conformance proof
associated projection
blocked/dynamic
budget exhaustion
cycle/coherence conflict
```

Create a table:

| Existing outcome | Certification meaning |
|---|---|
| established | candidate proof fact |
| disproved | Refuted where decisive |
| blocked/unresolved | Unknown |
| dynamic boundary | Unknown for static certification |
| budget exhausted | Unknown / reject |
| cancelled | no publication/result |
| internal failure | diagnostic/internal error |

### A1.08.3 — Define supported v1 fragment

Recommended v1:

- canonical subtype/equivalence predicates;
- exact generic substitution;
- canonical nominal trait conformance evidence;
- associated projection equality only when normalization is already exact/stable;
- conjunctions of supported predicates;
- variance-aware propagation;
- exact/closed domain reasoning;
- unconditional fallback coverage.

Initially Unknown unless separately proven:

- arbitrary negation;
- unconstrained negative-position recursion;
- user-code predicates;
- open associated computations without stable normalization;
- proof requiring runtime search;
- unbounded recursive theorem search.

### A1.08.4 — Define variance treatment

The certifier must reason over the actual variance of receiver parameters.

Do not infer:

```text
P(T) and S <: T
⇒ P(S)
```

unless P is proven downward closed in the relevant positions.

### A1.08.5 — Define budget behavior

Use existing semantic relation budgets where possible.

Budget exhaustion:

```text
never => Proven
```

It becomes Unknown with an actionable diagnostic if it affects source availability.

### A1.08.6 — Define diagnostics

Design stable diagnostics such as:

```text
conditional.contract.not-uniform
conditional.contract.open-domain
conditional.contract.unknown-conformance
conditional.contract.associated-type-unresolved
conditional.contract.negative-position
conditional.contract.budget-exceeded
```

Exact names can follow repository diagnostic conventions.

## Architecture probe A1.P-C1 — representative proof matrix

Create semantic-only test/probe cases:

```text
exact Point<Int>
covariant Box<Shape> with bad Box<Circle>
invariant receiver
fallback + specialization
associated-type equality
unknown conformance
negative-position predicate
Option<Never>
```

The goal is to validate that the proposed judgment has a deterministic result, not to land final B6 compiler behavior.

## Exit gate

Every initially supported predicate has one sound proof path, and every unsupported predicate fails closed with a reason.

---

# 17. Phase A1.09 — Certificate product and artifact/incremental contract

## Goal

Close A1.D-C5.

## Deliverable

Certificate schema contract in `CONDITIONAL-CERTIFICATION.md` plus artifact mapping.

## Tasks

### A1.09.1 — Define semantic product contents

Conceptual product:

```rust
struct ConditionalContractCertificate {
    receiver_domain: ...,
    entry_anchor: ...,
    advertised_contract: ...,
    proof_kind: ...,
    dependencies: ...,
    fallback_coverage: ...,
    coherence_dependencies: ...,
    access_dependencies: ...,
    stable_contract_anchor: ...,
}
```

Do not use process-local `TypeId` as portable identity.

### A1.09.2 — Distinguish from current selected-call product

Document explicitly:

```text
ConditionalDispatchSelection
    which conditional implementation/call edge was selected here

ConditionalSelectedCallCapability
    proof-bearing capability for that selected call edge

ConditionalContractCertificate
    proof that a static receiver domain may advertise contract C
```

The new certificate may reuse existing identity/evidence components but is not semantically the same object.

### A1.09.3 — Define stable identity vocabulary

Prefer existing artifact machinery:

- stable declaration/owner identities;
- canonical type recipes/fingerprints;
- stable callable refs;
- portable conformance/proof dependency IDs;
- canonical semantic fingerprints.

Reject:

- raw `TypeId`;
- `ObjRef`;
- pointer addresses;
- runtime `DispatchWorldId`;
- incidental arena order.

### A1.09.4 — Define dependency invalidation

A certificate must be invalidated when any required semantic dependency changes.

At minimum track:

```text
receiver-domain meaning
constraint proof facts
conformance witness identity
associated projection result
fallback callable/contract
override/coherence assumptions
access/viewer dependency
route contract fingerprint
```

### A1.09.5 — Define source-free artifact requirement

If executable code can depend on a certificate after source is unavailable, the artifact must carry enough stable evidence to reconstruct/validate that certificate without re-reading source.

The runtime still does not receive the source theorem prover.

### A1.09.6 — Define schema-version impact

A1 should identify whether adding certificate metadata requires:

- compiler artifact schema version bump;
- backward-read behavior;
- stale artifact rejection;
- Universe artifact regeneration later.

Do not perform that schema migration in A1 unless A0/current artifact work has explicitly scheduled it here. Produce the contract and B6/C handoff.

## Architecture probe A1.P-C2 — portable identity feasibility

Use current artifact serializer/identity APIs to demonstrate that the certificate's intended dependencies can be represented without raw runtime IDs.

If a required dependency has no stable identity today, record it as a B3/B6 prerequisite.

## Exit gate A1.G9-partial

Certificate identity and dependency semantics are portable in principle and sufficient for world compatibility validation.

---

# 18. Phase A1.10 — Runtime conditional guard contract

## Goal

Define the exact runtime responsibility without implementing the final B7 dispatcher.

## Tasks

### A1.10.1 — Define canonical lowering source

Runtime guard recipes must derive from the same canonical `InherentImplDomain` / generic-constraint meaning used by the checker.

No second hand-maintained condition language.

### A1.10.2 — Define guard input

A runtime guard may consume:

```text
exact runtime receiver specialization
captured DispatchWorld
lowered canonical type recipe
runtime type environment
runtime conformance environment
preselected stable semantic evidence
```

### A1.10.3 — Define forbidden behavior

A guard must not:

- execute arbitrary Telos user code;
- perform source-level name resolution;
- scan source impl declarations dynamically;
- rerun the semantic compiler solver;
- infer erased generic arguments from nominal class alone.

### A1.10.4 — Define exact-type interface

Freeze an abstract interface for B3/B7, e.g.:

```text
runtimeExactType(receiver) -> GroundRuntimeTypeEvidence
```

Requirements:

- independent of caller static view;
- canonical/semantic;
- GC-safe;
- usable by membership/subtype/guard plans;
- capable of representing generic/data/variant exact specialization.

A1 does not freeze physical object layout.

### A1.10.5 — Reuse existing runtime environments

Audit whether:

```text
RuntimeTypeEnvironmentId
RuntimeConformanceEnvironmentId
```

can provide part of the guard input.

Document missing paths rather than duplicating them.

### A1.10.6 — Define guard result

Guard result should be semantic:

```text
Applicable
NotApplicable
RuntimeEvidenceFailure/internal error
```

Unsupported static proof should have been rejected before execution; it must not become “try runtime and hope”.

### A1.10.7 — Define guard elision

An optimization may omit a guard only when equivalence to full exact-runtime selection is proven.

## Exit gate A1.G6

The VM responsibility is fully bounded and contains no source solver or arbitrary user-code predicate execution.

---

# 19. Phase A1.11 — Typed/Dynamic/reflection agreement and failure semantics

## Goal

Close A1.D-X1 and freeze cross-system behavior.

## Tasks

### A1.11.1 — Typed/Dynamic agreement law

Add a normative law:

> Given the same exact receiver, already evaluated arguments, captured world, viewer/access authority, and fixed generic arguments, typed and Dynamic sends select the same effective entry/arm whenever both operations are admitted.

Static typing changes proof/boundary obligations, not runtime method identity.

### A1.11.2 — Static-view independence

Explicit scenario:

```telos
let exact: Option<Circle> = ...
let broad: Option<Shape> = exact

// where both calls are legal:
exact.m(...)
broad.m(...)
```

Both must select the same exact-runtime behavior.

### A1.11.3 — Reflection split

Define two distinct reflection questions.

#### Static/viewer-certified reflection

```text
What contract is safe to advertise for T to viewer V?
```

Must agree with compiler certification.

#### Exact-effective runtime reflection

```text
What behavior is actually applicable to this exact receiver in W?
```

May report a more specific effective body/route.

Do not let one API silently conflate these meanings.

### A1.11.4 — World snapshot provenance

`TypingContext`, `MethodFamily`, and other snapshot-style reflection must expose/retain enough provenance to prevent mixing:

```text
metadata from W1
execution from W2
```

without reconciliation.

### A1.11.5 — Miss/error table

Freeze:

| Situation | Result |
|---|---|
| conditional guard false; fallback exists | continue to fallback |
| all contributions absent; no effective exact/rest entry | terminal miss / dNU |
| effective selector entry exists; no route arm admits arguments | `TypeError` |
| selected entry inaccessible | access error, not miss |
| Dynamic boundary argument/result mismatch | boundary `TypeError` |
| certificate Unknown at compile time | static unavailability/diagnostic |

### A1.11.6 — Access/viewer semantics

Static certified surface is viewer-relative where access affects availability.

Exact runtime behavior identity remains semantic; authority limits observation/invocation, not type identity.

## Exit gates A1.G7 and A1.G8

Pass when typed, Dynamic, static reflection, exact-effective reflection, and failure classification cannot disagree by construction.

---

# 20. Phase A1.12 — Current-spec adoption patch series

## Goal

Make A1 architecture current normative Telos semantics in the owning documents, without prematurely adopting unrelated Buildwork features.

A1 should land current-spec changes in a reviewable order.

## Commit/adoption sequence

### Commit S1 — dispatch-world language semantics

Targets:

```text
docs/spec/lang/dispatch/README.md
docs/specs/callables/families.md
docs/specs/callables/bound-methods.md
```

Add:

- one world per live send;
- nested send independence;
- frozen/live matrix cross-references;
- exact BoundMethod remains frozen;
- Family activation is live.

Do not specify Rust GC structure here.

### Commit S2 — callable reflection world/snapshot semantics

Target:

```text
docs/specs/callables/reflection.md
```

Add:

- MethodFamily snapshot world provenance;
- static certified surface vs exact effective behavior distinction where relevant;
- live reflective invocation world capture.

### Commit S3 — conditional impl certification

Targets:

```text
docs/spec/lang/objects/impl.md
docs/spec/lang/typing/generic-constraints.md
```

Replace the old static-evidence-only conditional-availability rule with:

```text
uniform certified contract
+
exact-runtime contribution applicability
```

Add `Proven/Refuted/Unknown` integration using existing proof vocabulary.

### Commit S4 — runtime typing/reification contract

Target:

```text
docs/spec/lang/reflection/runtime-typing.md
```

Add:

- exact runtime specialization evidence requirement;
- no nominal-class inference;
- DispatchWorld snapshot reconciliation;
- reflection result split.

Do not adopt B3's final descriptor representation.

### Commit S5 — VM DispatchWorld architecture

Target:

```text
docs/spec/arch/vm/execution.md
```

or a dedicated VM spec linked from it if the section becomes too large.

Add:

- immutable world ownership;
- current/candidate/active lease roots;
- publication transaction;
- safe point;
- initializer visibility;
- old-world retirement;
- re-entry/fiber/GC contract.

### Commit S6 — artifact and cache compatibility

Target:

```text
docs/spec/toolchain/builds-artifacts-and-caches.md
```

plus compiler-artifact owner if separate.

Add:

- portable certificate dependency identity;
- no persisted world-local IDs;
- invalidation/recompile/rejection behavior;
- world-sensitive cache scoping.

### Commit S7 — ownership map

Target:

```text
docs/spec/README.md
```

Update semantic ownership entries only after the actual owner documents exist.

### Commit S8 — A1 cross-document audit and checkpoint

Targets:

```text
docs/implementation/.../A1-architecture-closure/*
```

No semantic changes in this final commit; evidence/closure only.

## Scope guard

Do not use A1 spec adoption as an excuse to adopt:

- full route-set syntax;
- complete Buildwork surface algebra;
- class tower;
- final proxy API;
- proto.

Reference those as future consumers.

## Exit gate A1.G10

Pass only when the current owner specs contain the A1 rules. Ratified Buildwork text alone is insufficient.

---

# 21. Phase A1.13 — Architecture verification and hostile cases

## Goal

Turn every major A1 law into an executable or executable-later verification case.

## Deliverable

`VERIFICATION-MATRIX.md`.

Each row:

```text
Case ID
scenario
A1 invariant
expected semantic result
current behavior
A1 probe status
future production test owner
downstream phase
```

## World cases

### A1.V-W1 — in-flight coherence

```text
S captures W1
W2 publishes
S continues all behavior-sensitive decisions using W1
```

### A1.V-W2 — nested freshness

```text
outer send W1
publish W2
nested send captures W2
```

### A1.V-W3 — failed candidate

Candidate validation failure leaves W active with no partial index/cache state.

### A1.V-W4 — exact BoundMethod

BoundMethod created under W1 calls captured Method after W2.

### A1.V-W5 — live Family

Family created under W1 activates current behavior under W2.

### A1.V-W6 — MethodFamily snapshot

Snapshot captured under W1 does not change under W2.

### A1.V-W7 — escaped Proceed

Proceed invocation after W2 captures W2 for target send.

### A1.V-W8 — negative cache

Miss under W1 does not survive as semantic truth under W2.

### A1.V-W9 — old world GC

Old world survives forced GC while leased.

### A1.V-W10 — staged candidate GC

Candidate survives forced GC before publication.

### A1.V-W11 — unwind

World lease released on error/unwind.

### A1.V-W12 — native re-entry

Outer W1 selection remains coherent; nested send uses its own captured world.

### A1.V-W13 — fiber suspension

If a world-sensitive operation can suspend, parked fiber retains required world state.

### A1.V-W14 — new exact selector compatibility

Adding a selector is rejected when it invalidates loaded negative/direct assumptions.

## Conditional cases

### A1.V-C1 — exact positive

Exact receiver; condition proven; certificate Proven.

### A1.V-C2 — covariant unsoundness

Static broad type proof does not certify when an admissible exact subtype violates the guard/contract.

### A1.V-C3 — invariant domain

Invariant receiver domain permits simpler exact proof.

### A1.V-C4 — fallback coverage

Fallback + specialization certifies one contract.

### A1.V-C5 — compatible override

Override preserves parameter/result contract.

### A1.V-C6 — breaking override

Possible subtype override violates C → Refuted/Unknown.

### A1.V-C7 — unknown conformance

No static advertisement.

### A1.V-C8 — associated-type unresolved

Unknown, not true.

### A1.V-C9 — negative position

No downward-closure assumption without proof.

### A1.V-C10 — `Option<Never>`

`None` participates in receiver domain.

### A1.V-C11 — false guard/fallback

Fallback runs.

### A1.V-C12 — false guard/no fallback

Terminal miss.

### A1.V-C13 — entry/no arm

`TypeError`, not dNU.

### A1.V-C14 — static-view independence

Two static views, one exact receiver → same runtime selected entry.

### A1.V-C15 — typed/Dynamic agreement

Same exact receiver/args/world → same entry.

### A1.V-C16 — reflected static surface

Compiler and reflected certified surface agree.

### A1.V-C17 — exact-effective reflection

Runtime query can show exact applicability without changing static contract semantics.

## Publication/certificate cases

### A1.V-X1 — compatible body replacement

Body changes, certified contract preserved → compatible.

### A1.V-X2 — result widening

Result violates certified covariance → reject/recompile.

### A1.V-X3 — fallback removal

Loaded certificate loses coverage → reject/recompile.

### A1.V-X4 — access narrowing

Loaded viewer contract breaks → reject/recompile.

### A1.V-X5 — future exact subtype

New subtype violates open-domain certificate → reject/recompile.

### A1.V-X6 — source-free certificate

Portable artifact roundtrip retains proof dependencies without raw runtime IDs.

### A1.V-X7 — stale proof invalidation

Changed dependency invalidates old certificate.

## Exit gate A1.G11

Pass when every scenario has an expected result and a future executable-test owner; architecture choices may not be left to future test authors.

---

# 22. Phase A1.14 — Cross-document consistency audit

## Goal

Prove A1 did not create parallel semantic authorities or stale contradictory wording.

## Required searches

### World model

Search:

```text
world_version
runtime-world version
method table mutation
current behavior
live lookup
snapshot
frozen
later replacement
current implementation
```

Classify every hit in current specs.

### Conditional behavior

Search:

```text
conditional implementation
static type evidence
runtime probing
conditional member
applicability
ConditionalDispatchSelection
```

No current normative text should still say that static proof of the impl clause alone universally establishes surface availability if that contradicts the new certificate rule.

### Runtime type specialization

Search:

```text
infer erased generic
runtime class
exact specialization
RuntimeTypeEnvironment
reified
```

Ensure A1 does not accidentally authorize nominal-class guessing.

### Reflection

Search:

```text
MethodFamily
snapshot
current behavior
respondsTo
understands
TypingContext
runtime-world
```

Ensure live/snapshot meanings are consistent.

### Artifact/cache

Search:

```text
TypeId
world id
world_version
portable
cache
semantic identity
```

Ensure process-local identity is not specified as portable meaning.

## Consistency table

Create:

```text
statement
owner
secondary references
conflicting stale text
resolution
```

## Exit gate

Zero unresolved normative contradictions in the A1 domains.

---

# 23. Phase A1.15 — Downstream interface freeze

## Goal

Give B3, B6, and B7 precise contracts without implementing their internals.

## B3 handoff

Create `handoffs/B3-reification.md`.

B3 must provide:

```text
authoritative exact runtime ground type recovery
canonical runtime type identity
portable/canonical type recipe/fingerprint identity
GC-safe lifetime for exact specialization evidence
relation-cache scoping compatible with world/lifetime rules
```

B3 may choose representation.

B3 must not:

- infer generic specialization from nominal class;
- make world-local IDs portable;
- create a second subtype relation.

## B6 handoff

Create `handoffs/B6-surfaces.md`.

B6 must implement:

```text
conditional entry in static/viewer surface
iff
A1 certification == Proven
```

B6 must:

- reuse A1 proof result;
- preserve Unknown as unavailable;
- expose actionable diagnostics;
- keep viewer authority in the surface query;
- emit/retain certificate dependency products.

B6 must not:

- expose a conditional member merely because one impl condition holds at the static head;
- use presentation-only `receiver_effective_conditional_members` as proof.

## B7 handoff

Create `handoffs/B7-dispatch.md`.

B7 live send pipeline:

```text
evaluate receiver/arguments
→ capture W
→ recover exact receiver specialization
→ exact lookup in W
→ conditional applicability in W
→ rest fallback if applicable
→ fix route G as required
→ select route arm
→ access/boundary checks
→ invoke
```

All world-sensitive caches are world-scoped/guarded.

B7 must introduce the actual runtime world publisher/registry and migrate method lookup authority.

B7 must not:

- keep `ClassObject.methods` as an independent live authority;
- rerun source proof search;
- select a different body based on static receiver annotation.

## Exit gate A1.G12

Pass when B3/B6/B7 can begin without reopening A1's semantic decisions.

---

# 24. Recommended implementation sequence and dependency DAG

The detailed sequence is:

```text
A1.00 intake
  ↓
A1.01 ownership
  ├───────────────────────────────┐
  ↓                               ↓
A1.02 world semantics          A1.07 conditional judgment
  ↓                               ↓
A1.03 install audit           A1.08 proof fragment
  ↓                               ↓
A1.04 transaction            A1.09 certificate/artifact
  ↓                               ↓
A1.05 GC/lifetime            A1.10 runtime guard
  ↓                               ↓
A1.06 compatibility              │
  └───────────────┬───────────────┘
                  ↓
       A1.11 agreement/failure semantics
                  ↓
       A1.12 current-spec adoption
                  ↓
       A1.13 verification matrix
                  ↓
       A1.14 consistency audit
                  ↓
       A1.15 downstream interface freeze
                  ↓
             A1 CHECKPOINT
```

Parallelism:

- A1.02–A1.06 can be handled by a world/runtime architecture agent.
- A1.07–A1.10 can be handled by a type-system/evidence agent.
- A1.01 and A1.12 should remain centrally coordinated because they control normative ownership.
- A1.11 is the hard join and should not be delegated to only one side.
- A1.14 must be independently reviewed.

---

# 25. Detailed source-seam mapping

A1 does not implement the final source changes, but the plan must map the future takeover seams.

## 25.1 World/runtime seams

| Source seam | Current role | A1 action | Future owner |
|---|---|---|---|
| `telos-core/src/heap/class.rs::ClassObject.methods` | live exact behavior authority | classify for migration | B7 |
| `ClassObject.rest_methods` | live rest authority | classify for migration | B7 |
| `ClassObject.base_names` | flattened secondary index | determine world/cache ownership | B7/B8 |
| `lookup_method_in_hierarchy` | live class-map lookup | define world-aware replacement contract | B7 |
| `VM.world_version` | global IC invalidation generation | retain only as transitional/possible generation | B7 |
| `install_method_binding` | validation + immediate mutation | future world transaction entry seam | B7 |
| bootstrap/native installers | direct mutation | converge on initial builder/publisher | B7 |
| `vm/gc.rs` root enumeration | VM roots | add future world roots/leases | B7 |
| `heap/trace.rs` | object graph tracing | ensure world-held Methods stay reachable | B7 |
| inline caches in chunks | class+version cache | migrate to world-safe guard | B7 |
| `primitive/typing.rs` runtime world value | currently exposes version-like value | reconcile with world identity contract | B7/B8 |

## 25.2 Conditional semantic seams

| Source seam | Current role | A1 action | Future owner |
|---|---|---|---|
| `InherentImplDomain` | canonical conditional domain | reuse as proof/guard input | B6/B7 |
| `ConditionalDispatchSelection` | selected conditional call identity | preserve; distinguish from certificate | B6/B7 |
| `ConditionalSelectedCallCapability` | proof-bearing selected call capability | reuse components; not universal certificate | B6/B7 |
| `receiver_effective_conditional_members` | presentation/editor projection | explicitly non-authoritative for certification | B6 |
| checker conditional resolver | static selected-call proof | extend with certificate query | B6 |
| semantic artifact import/export | transports conditional selection | extend with certificate dependency product | B6/C |
| runtime `InvokeConditional` path | executes lowered conditional call | migrate to exact-world guard semantics | B7 |
| `select_conditional_method` | runtime conditional/fallback selection | future world-aware shared kernel | B7 |

## 25.3 Runtime typing/evidence seams

| Source seam | Role | Future use |
|---|---|---|
| `RuntimeTypeEnvironmentId` | runtime generic substitutions | exact guard input |
| `RuntimeConformanceEnvironmentId` | preselected conformance execution | exact guard/conformance input |
| `RuntimeTypeRecipe` | canonical runtime type instantiation | exact specialization/guard |
| membership/type-test kernel | authoritative runtime membership | reuse relation semantics |
| artifact portable type recipes | stable source-free meaning | certificate dependency identity |

---

# 26. Architecture decision recommendations

The implementer should not reopen these recommendations without evidence that they conflict with current Telos.

## 26.1 World representation

Preferred:

```text
VM-owned immutable DispatchWorld objects
+
compact runtime world handle/lease
+
explicit GC traversal of all retained worlds
```

Why:

- current VM already centralizes root enumeration;
- frame/runtime structures prefer compact IDs;
- `Arc` alone cannot root Telos heap handles;
- old-world retirement becomes explicit.

## 26.2 Bootstrap

Preferred:

```text
build unpublished W0
install primordial/native/source core behavior into builder
validate
publish W0 once
```

Where existing bootstrap requires staged execution, document a trusted bootstrap-only staged scope rather than permanently bypassing world publication.

## 26.3 Live updates

Preferred:

```text
begin transaction from W
apply contributions to candidate W'
validate structural/link invariants
validate loaded-contract compatibility
publish atomically
```

## 26.4 Unknown compatibility

Preferred:

```text
Unknown => reject/recompile
```

not cache invalidation plus optimistic publication.

## 26.5 Conditional proof

Preferred:

```text
sound bounded proof fragment
+
Unknown for unsupported cases
```

not a universal solver project.

## 26.6 Exact-runtime guards

Preferred:

```text
lowered canonical recipes + retained type/conformance evidence
```

not runtime impl search.

## 26.7 Open-domain certificates

Preferred:

```text
prove current uniform contract
+
record open-domain dependency
+
future publication must preserve it
```

This avoids enumerating infinite future receiver sets.

---

# 27. Performance and representation constraints

A1 is not the performance optimization phase, but it must prevent architecture that predictably destroys the dispatch fast path.

## Requirements

### 27.1 Send fast path

World capture should be representable as:

```text
one current-world handle load
```

not a global lock or expensive snapshot copy.

### 27.2 Immutable lookup

World publication may use persistent/copy-on-write maps, dense tables, or rebuilt immutable tables.

A1 should not mandate one storage structure.

### 27.3 Frame size

Do not casually insert a fat reference-counted world object into every `CallFrame` without measuring.

This motivates the compact handle/lease option.

### 27.4 Cache compatibility

Existing `(class, world_version)` ICs may become:

```text
(receiver class, world id/generation, selector/callsite)
```

or a world-owned cache.

The exact design belongs to B7.

### 27.5 Old-world retention

World lifecycle must be bounded by actual references/leases; A1 must not imply all historical worlds remain reachable.

## Probe recommendation

Record approximate:

```text
size_of::<CallFrame>()
size_of::<candidate world handle>()
world capture overhead
root traversal cost per retained world
```

only to eliminate obviously bad representation choices.

No A1 completion threshold should be invented without baseline measurements.

---

# 28. Diagnostics and migration plan

The A1 conditional rule deliberately narrows some currently accepted programs.

## Required migration diagnostic model

When current static evidence is insufficient for uniform certification, emit a diagnostic that distinguishes:

```text
condition false for known exact subtype
open domain prevents universal proof
unsupported predicate form
associated projection unresolved
conformance unknown
proof budget exhausted
override/fallback coverage incomplete
```

## Suggested source guidance

Where valid, diagnostics may recommend:

- make receiver type exact/invariant;
- add an unconditional compatible fallback;
- strengthen generic bounds;
- close/seal the receiver domain;
- move operation to a protocol/trait whose conformance expresses the guarantee;
- restructure the conditional API.

Do not recommend Dynamic as a proof substitute.

## World publication diagnostics

Candidate rejection should identify:

```text
changed behavior key
loaded contract/certificate affected
compatibility fact that failed or remained Unknown
recompile/restart requirement if applicable
```

This will matter for REPL/dev workflows.

---

# 29. Verification commands and evidence policy

A1 is documentation/architecture-heavy, but source probes and spec changes should still use reproducible gates.

## 29.1 Basic repository gates

After each spec/documentation patch:

```bash
git diff --check
```

Run repository documentation/link/spec validation if existing scripts expose it.

## 29.2 Source characterization gates

Use targeted existing tests around:

```text
conditional dispatch
BoundMethod stability
Family live lookup
MethodFamily snapshots
runtime typing environments
artifact roundtrip
GC/fiber roots
inline caches
```

Discover exact test names from the frozen tree; do not invent passing evidence from this plan.

## 29.3 Workspace compile gate

If any probe or test-only source is retained:

```bash
cargo check -j 2 --workspace
```

or the repository's current resource-safe equivalent.

## 29.4 Artifact probes

For certificate identity prototypes, use current compiler-artifact targeted tests and source-free roundtrip infrastructure.

Record command and exact test status.

## 29.5 Evidence statuses

Only:

```text
PASS
FAIL
BLOCKED
NOT RUN
TIMEOUT
ENVIRONMENT FAILURE
```

No “probably passes”.

---

# 30. A1 acceptance gates

## A1.G0 — baseline

- [ ] exact repository SHA recorded;
- [ ] Buildwork decision head confirmed;
- [ ] A0 inputs linked;
- [ ] historical evidence distinguished from current facts.

## A1.G1 — semantic ownership

- [ ] one owner for world capture;
- [ ] one owner for conditional availability;
- [ ] one owner for proof algebra;
- [ ] one owner for VM publication/lifetime;
- [ ] one owner for artifact certificate portability;
- [ ] surfaces ownership/pre-gate recorded.

## A1.G2 — world semantic closure

- [ ] published world immutability;
- [ ] one world/send;
- [ ] nested sends;
- [ ] frozen/live matrix;
- [ ] proxy shape vs live target;
- [ ] snapshot provenance.

## A1.G3 — publication closure

- [ ] logical transaction boundary;
- [ ] staged candidate;
- [ ] initializer visibility;
- [ ] safe publication point;
- [ ] failed candidate semantics;
- [ ] side-effect non-rollback statement.

## A1.G4 — GC/lifetime closure

- [ ] current world root;
- [ ] candidate root;
- [ ] in-flight lease;
- [ ] fiber/re-entry/unwind;
- [ ] old-world retirement;
- [ ] frozen callable rooting.

## A1.G5 — conditional certification

- [ ] universal exact-receiver domain;
- [ ] contract contents;
- [ ] fallback coverage;
- [ ] override composition;
- [ ] open-domain strategy;
- [ ] `Option<Never>` case.

## A1.G6 — guard closure

- [ ] one canonical semantic condition authority;
- [ ] no arbitrary user code;
- [ ] no runtime source solver;
- [ ] exact runtime type evidence interface;
- [ ] existing runtime environment reuse classified.

## A1.G7 — agreement

- [ ] typed/Dynamic same effective behavior;
- [ ] static-view independence;
- [ ] reflected static surface agreement;
- [ ] exact-effective reflection distinction.

## A1.G8 — failure semantics

- [ ] guard false/fallback;
- [ ] terminal miss/dNU;
- [ ] present entry/no arm `TypeError`;
- [ ] access failure;
- [ ] static Unknown;
- [ ] boundary type failure.

## A1.G9 — certificate/world compatibility

- [ ] stable certificate identity;
- [ ] explicit dependencies;
- [ ] no portable world/arena IDs;
- [ ] publication preserves loaded certificates;
- [ ] unknown compatibility fails closed;
- [ ] source-free transport contract.

## A1.G10 — current-spec adoption

- [ ] owners contain the new rules;
- [ ] `docs/spec/README.md` ownership updated;
- [ ] no Buildwork-only semantic dependency remains for A1.

## A1.G11 — verification matrix

- [ ] all W/C/X hostile cases have expected results;
- [ ] probe results recorded;
- [ ] future executable test owners assigned.

## A1.G12 — downstream interface freeze

- [ ] B3 handoff complete;
- [ ] B6 handoff complete;
- [ ] B7 handoff complete;
- [ ] no downstream phase must invent A1 semantics.

A1 status may be `COMPLETE` only when G0–G12 pass.

---

# 31. Stop conditions

Stop the affected workstream and escalate if:

1. immutable old/staged worlds cannot be rooted without unbounded retention;
2. current initialization semantics require an observably half-published world;
3. no stable identity exists for a certificate dependency needed after source removal;
4. uniform certification can only be implemented by executing arbitrary user code or unbounded runtime proof search;
5. open receiver domains cannot be made sound through proof + publication compatibility;
6. typed and Dynamic dispatch would intentionally choose different effective entries for the same runtime operation;
7. exact specialization requires guessing from nominal class;
8. a semantic cache must become the only authority for correctness;
9. current-spec ownership cannot be assigned without duplicated conflicting rules;
10. the selected world publication boundary invalidates core bootstrap behavior and no coherent staged alternative exists.

Escalation packets must include:

```text
observed source/spec evidence
minimal counterexample
which A1 invariant fails
options
recommended decision
downstream impact
```

---

# 32. Independent review requirements

A1 should receive at least two independent reviews.

## Review R1 — type-system/soundness

Check:

- covariance counterexamples;
- open-domain reasoning;
- fallback/override composition;
- `Never`;
- proof Unknown;
- artifact stability;
- typed/Dynamic agreement.

## Review R2 — runtime/lifetime

Check:

- publication ordering;
- re-entry;
- GC roots;
- fibers;
- candidate failure;
- caches;
- exact/frozen callable retention.

A third cross-spec reviewer should sample the final adoption patch for duplicated authority.

A1 lead reconciles reviews; reviewers should not independently rewrite normative semantics.

---

# 33. Suggested logical commit series

If the working branch and review process permit commits, use small semantic changesets.

1. `docs(buildwork): initialize A1 architecture closure checkpoint`
2. `docs(spec): define live-send dispatch-world semantics`
3. `docs(spec): define dispatch-world publication and lifetime`
4. `docs(spec): adopt uniform conditional contract certification`
5. `docs(spec): define exact-runtime conditional guard boundary`
6. `docs(spec): align callable reflection and frozen-live behavior`
7. `docs(spec): define certificate artifact and publication compatibility`
8. `docs(buildwork): certify A1 architecture and downstream interfaces`

Do not mix the B7 runtime cutover into these commits.

---

# 34. Recommended agent/workstream assignment

| Agent | Responsibility | Forbidden scope |
|---|---|---|
| **A1 lead** | decision ledger, ownership, integration, checkpoint | unilateral runtime/type decisions without review |
| **World architect** | A1.02–A1.06, source install/GC audit | implementing final B7 route sets |
| **Type-system architect** | A1.07–A1.10, proof/certificate model | building full B6 surfaces |
| **Spec integrator** | A1.12 current-spec patches | duplicating semantics across owners |
| **Artifact reviewer** | stable IDs, invalidation, source-free proof transport | redesigning whole artifact system |
| **Runtime reviewer** | GC/fibers/re-entry/caches | optimization work unrelated to world correctness |
| **Soundness reviewer** | counterexamples/variance/Unknown/open-domain proofs | API aesthetics |
| **Closure auditor** | A1.13–A1.15 | inventing new decisions during signoff |

Parallel work is encouraged only after A1.G1 ownership closes.

---

# 35. Detailed handoff instruction for the implementing agent

> Execute A1 as an architecture-closure and current-spec-adoption program. Begin by pinning the current repository SHA and reconciling it with A0. Do not assume the historical P0 checkpoint reflects current source. Build the current behavior-installation call graph and conditional-evidence product ledger before editing normative specifications.
>
> Define the DispatchWorld language semantics first: published worlds are immutable; each live send captures one world; nested sends capture independently; exact Methods/BoundMethods and reflective MethodFamily snapshots remain frozen while ordinary Families, Proceed and proxy target sends remain live. Then determine the runtime publication contract by auditing actual class/method/impl/bootstrap initialization order. Decide and document the logical update boundary, staged initializer visibility, failure semantics and VM-safe publication point.
>
> In parallel, define the uniform conditional-certification judgment. Do not equate the existing `ConditionalDispatchSelection` or `ConditionalSelectedCallCapability` with the new certificate. The certificate proves an advertised contract over every admissible exact receiver specialization of the static receiver domain; runtime execution still evaluates exact-receiver applicability and may select a different compatible implementation. Use a `Proven / Refuted / Unknown` model; Unknown and budget exhaustion are never proof.
>
> Design certificate dependencies using existing stable semantic/artifact identities. Runtime world IDs, arena `TypeId`s, heap `ObjRef`s and pointer identity are nonportable. Define how loaded certificates constrain future world publication: a candidate world that cannot prove compatibility is rejected or requires recompilation.
>
> Close the runtime boundary: exact receiver specialization comes from authoritative retained runtime type evidence; the VM never guesses erased generics from a nominal class and never reruns source proof search. Lower canonical guard recipes from the semantic condition authority and reuse existing runtime type/conformance environments where appropriate.
>
> Adopt only the A1 cross-cutting semantics into current `docs/specs`, preserving each document's ownership. Do not prematurely adopt the entire Buildwork class tower, surfaces, route sets, proxies or proto. Keep VM rooting/publication mechanics in VM specifications and observable send behavior in callable/language specs.
>
> Build the verification matrix before declaring completion. In particular cover in-flight W1 versus published W2, nested send freshness, old-world GC retention, failed candidate preservation, exact BoundMethod stability, live Family activation, covariance counterexamples, fallback coverage, `Option<Never>`, unknown conformance, typed/Dynamic agreement, static versus exact-effective reflection, source-free certificate roundtrip and publication rejection on certificate breakage.
>
> Mark A1 complete only when A1.G0–A1.G12 all pass and the B3/B6/B7 handoff files contain frozen interfaces that require no new A1 semantic decisions.

---

# 36. Final implementation sequence summary

```text
A1.00  freeze A1 baseline and decisions
A1.01  assign current-spec ownership
A1.02  specify DispatchWorld semantics
A1.03  audit every behavior installation path
A1.04  decide transaction + initializer visibility
A1.05  decide world ownership / GC / leases
A1.06  decide publication compatibility
A1.07  define uniform conditional certification
A1.08  define proof algebra + bounded proof fragment
A1.09  define certificate identity/dependencies/artifacts
A1.10  define runtime guard + exact type evidence boundary
A1.11  close typed/Dynamic/reflection + failure semantics
A1.12  adopt into current specs
A1.13  build and execute architecture verification/probes
A1.14  global consistency audit
A1.15  freeze B3/B6/B7 interfaces and close checkpoint
```

The critical join is:

```text
world publication compatibility
            +
conditional certificate dependencies
            ↓
candidate W' can publish only if every loaded contract remains valid
```

That join is the architectural reason A1 exists.

---

# 37. Source anchors for execution

The implementing agent should inspect the pinned versions of at least the following.

## Buildwork / predecessor architecture

- `docs/work/history/buildwork/README.md`
- `docs/work/history/buildwork/telos-buildwork-p0-requirements-analysis.md`
- `docs/work/history/buildwork/telos-buildwork-p0-implementation-plan.md`
- `docs/work/history/buildwork/ratified/route-sets.md`
- `docs/work/history/buildwork/ratified/surfaces.md`
- `docs/work/history/buildwork/ratified/typed-dispatch.md`
- `docs/spec/lang/reflection/runtime-typing.md`
- `docs/work/history/buildwork/ratified/methods.md`
- `docs/work/history/buildwork/ratified/families.md`
- `docs/work/history/buildwork/ratified/final-members.md`
- `docs/work/history/buildwork/ratified/typed-interception.md`
- `docs/spec/lang/reflection/authority.md`
- `docs/implementation/BUILDWORK-P0/C1-architecture/CHECKPOINT.md`
- `docs/implementation/BUILDWORK-P0/C1-architecture/dispatch-world-amendment.md`
- `docs/implementation/BUILDWORK-P0/C1-architecture/conditional-dispatch-amendment.md`

## Current normative specs

- `docs/spec/README.md`
- `docs/spec/lang/objects/impl.md`
- `docs/spec/lang/typing/generic-constraints.md`
- `docs/spec/lang/dispatch/README.md`
- `docs/spec/lang/dispatch/typed-callables.md`
- `docs/specs/callables/bound-methods.md`
- `docs/specs/callables/families.md`
- `docs/specs/callables/reflection.md`
- `docs/spec/lang/reflection/runtime-typing.md`
- `docs/spec/arch/vm/execution.md`
- `docs/spec/toolchain/builds-artifacts-and-caches.md`

## Current implementation seams

- `telos-core/src/heap/class.rs`
- `telos-core/src/vm/mod.rs`
- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/vm/send.rs`
- `telos-core/src/vm/gc.rs`
- `telos-core/src/vm/bootstrap.rs`
- `telos-core/src/native/install.rs`
- `telos-core/src/typing/environment.rs`
- `telos-core/src/typing/conformance_environment.rs`
- `telos-semantic/src/impls.rs`
- `telos-semantic/src/dispatch.rs`
- `telos-semantic/src/checker/context.rs`
- `telos-semantic/src/checker/analysis.rs`
- `telos-semantic/src/artifact/`
- `telos-compiler-artifact/`

The executing agent must re-pin these source paths to its actual starting SHA; line numbers and implementation details may have changed after the planning baseline.

---

# 38. Completion statement

A1 is not complete merely because the Buildwork documents contain BW-149 and BW-151.

It is complete when current Telos has an adopted architecture in which:

```text
static code relies on stable conditional contract evidence
            ↓
runtime publication preserves that evidence
            ↓
one live send observes one immutable behavior world
            ↓
exact runtime specialization determines applicable behavior
            ↓
typed, Dynamic and reflection semantics remain coherent
```

and the runtime/compiler implementation phases can realize that architecture without making new semantic choices.

