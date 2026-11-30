# Telos Buildwork — P0 Architecture Closure Implementation Plan

> **Specification migration note (2026-11-16).** Historical references below to
> `docs/work/history/buildwork/ratified/core-traits.md` / `core-traits.md` now resolve
> semantically to [the authoritative trait corpus](../../../../spec/lang/traits/README.md)
> and its [migration-status appendix](../../../../spec/lang/traits/migration-status.md).
> Historical `core-errors.md` references resolve to
> [diagnostics](../../../../spec/lang/diagnostic/README.md), especially the
> [planned taxonomy](../../../../spec/lang/diagnostic/planned-taxonomy.md) and
> [migration status](../../../../spec/lang/diagnostic/migration-status.md). The old
> filenames are retained in historical prose/quoted evidence intentionally.


**Status:** implementation plan derived from `telos-buildwork-p0-requirements-analysis.md`

**Scope:** seven P0 architecture blockers identified in the buildwork audit

**Primary target:** `docs/buildwork` ratified future proposal plus the compiler/runtime architecture required to make the ratified model implementable

**Execution style:** specification-first, architecture-gated, incremental, evidence-producing

**Source analysis:** `telos-buildwork-p0-requirements-analysis.md`

---

# 1. Purpose

This plan converts the P0 requirements analysis into an ordered execution program.

The objective is not merely to edit seven isolated specification defects. The objective is to close the semantic architecture around:

1. conditional receiver-specialized behavior;
2. hash-key equivalence;
3. finality through protocol/proxy views;
4. exact proxy reification;
5. global route-arm publication and world age;
6. exact `Method.bind`;
7. Dynamic generic inference for route sets.

The plan assumes the P0 analysis is the semantic basis. It does not reopen those requirements unless an implementation probe demonstrates that one of the proposed invariants is unimplementable or contradicts an already-ratified authority.

The work is organized so that the highest-risk semantic foundations are ratified before implementation commits to incompatible runtime layouts or public reflective APIs.

---

# 2. Target end-state

After completion, the buildwork proposal should have one coherent runtime model:

```text
ordinary/live send
        ↓
capture latest published DispatchWorld W
        ↓
recover exact receiver runtime specialization
        ↓
locate candidate selector family/head
        ↓
filter conditional contributions using receiver specialization + W
        ├─ no effective selector → terminal miss / dNU
        ↓
effective route set
        ↓
fix one G
        ↓
substitute G into every surviving arm
        ↓
least admitting arm by runtime argument TypeIds
        ├─ no arm → TypeError
        ↓
access + exact-target finality/interception policy
        ↓
invoke exact implementation
```

The supporting model must also satisfy:

```text
Hash conformance
    = key-equivalence witness + compatible hash witness

Proxy.of(...)
    static result = requested surface/protocol
    exact runtime type = generated proxy type

Method<H,Sel,A>.bind(...)
    = exact BoundMethod<H,Sel,A>

MethodFamily.bind(...)
    = BoundMethodFamily
```

---

# 3. Workstream map

The seven P0s collapse into four implementation workstreams.

| Workstream | P0s | Primary owner |
|---|---|---|
| WS-A Dispatch world and route semantics | P0-01, P0-05, P0-07 | `surfaces.md`, `route-sets.md`, `typed-dispatch.md` |
| WS-B Hash/key algebra | P0-02 | `core-traits.md`, `class-tower.md` |
| WS-C Proxy/finality/reification | P0-03, P0-04 | `final-members.md`, `typed-interception.md`, `reified-types.md`, `reflection.md` |
| WS-D Exact method binding | P0-06 | `methods.md`, `families.md`, `route-sets.md` |

Dependency structure:

```text
WS-A1 DispatchWorld
   ↓
WS-A2 conditional exact-receiver behavior
   ↓
WS-A3 Dynamic G
   ↓
WS-C proxy world/finality integration

WS-C exact proxy type can be designed after WS-A1,
but proxy synthesis should not land before WS-C finality.

WS-D is mostly independent after route-arm identity is stable.

WS-B can proceed independently and should not wait on dispatch work.
```

---

# 4. Execution policy

## 4.1 Specification-first gate

No runtime implementation should begin for a P0 area until its owning buildwork documents have a coherent normative rule set.

For each P0:

```text
requirements
→ normative amendment
→ consistency audit
→ implementation design
→ implementation
→ focused tests
→ cross-feature tests
→ acceptance evidence
```

## 4.2 One semantic authority per operation

Do not add parallel runtime algorithms.

Specifically:

- conditional dispatch must reuse the same canonical conditional-domain/evidence products;
- Dynamic route generic inference must be one shared kernel;
- key equality/hash must be one shared semantic witness;
- world publication must be one runtime behavior authority;
- proxy finality must consult exact target effective behavior rather than duplicate finality state.

## 4.3 No silent fallback

The implementation must fail closed where future semantics cannot yet be represented.

Examples:

- a conditional route requiring runtime proof that cannot be lowered;
- a Hash implementation lacking a valid key-equivalence witness;
- a transforming proxy that cannot preserve a final route;
- an incompatible world update that would invalidate compiled static contracts.

Do not preserve unsound behavior merely to keep an existing API running.

---

# 5. Phase 0 — Preparation and baseline freeze

## Goal

Establish an implementation baseline and isolate P0 work from unrelated buildwork edits.

## Tasks

### P0.0.1 Record baseline

Create an implementation checkpoint documenting:

```text
repository revision
buildwork decision log head
ratified document versions
current route-set proposal version
current compiler/runtime test status
```

### P0.0.2 Create P0 implementation program directory

Recommended:

```text
docs/implementation/BUILDWORK-P0/
├── CHECKPOINT.md
├── P0-dispatch-world/
├── P1-conditional-dispatch/
├── P2-dynamic-g/
├── P3-hash-key-relation/
├── P4-final-proxy/
├── P5-proxy-reification/
├── P6-method-bind/
└── P7-integration-certification/
```

Naming can be adapted to repository conventions, but keep one coherent program.

### P0.0.3 Add semantic decision ledger

The P0 program should maintain a local table of:

```text
decision
owning ratified document
invariant IDs
implementation status
tests
superseded rules
```

### P0.0.4 Baseline search inventory

Run repository-wide searches for:

```text
ROUTE-GLOBAL-ARMS
ROUTE-INSTANTIATE-FIRST
DSP-DYNAMIC-GENERIC-INFER
ROUTE-CONDITIONAL-GUARD
FIN-NOT-INTERCEPTED
REFL-NO-UNWRAP
TypeDescriptor.of(proxy)
BoundMethod<
Method.bind
HASH-AGREE
HASH-DATA
DERIVE-HASH
ANY-KEY-RELATION
same_value_zero
ordered_hash
ConditionalDispatchSelection
ConditionalSelectedCallCapability
behavior version
world version
```

Record all semantic and runtime consumers before editing.

## Exit criteria

- baseline revision and test state recorded;
- all P0 semantic references inventoried;
- no implementation task begins without a named owning invariant.

---

# 6. Phase 1 — DispatchWorld architecture

## Scope

P0-05.

## Goal

Ratify and implement the temporal authority under which route sets, conditional behavior, finality and behavior-sensitive caches operate.

This phase is foundational because every later runtime decision must know which behavior world it belongs to.

---

## 6.1 Specification work

### Amend `route-sets.md`

Add normative world semantics:

```text
WORLD-IMMUTABLE
WORLD-ATOMIC-PUBLISH
WORLD-SEND-LATEST
WORLD-ONE-SEND
WORLD-STATIC-COMPAT
WORLD-GLOBAL-ARM
WORLD-METHOD-FROZEN
WORLD-FAMILY-SNAPSHOT
WORLD-FAMILY-LIVE
WORLD-PROCEED-LIVE
WORLD-PROXY-SHAPE
WORLD-CACHE
```

Clarify `ROUTE-GLOBAL-ARMS`:

- “linked” means present in one immutable `DispatchWorld`;
- a later published world may contain additional compatible arms;
- a send never mixes route data from two worlds.

### Amend `typed-dispatch.md`

State:

```text
an ordinary send captures one DispatchWorld at the send boundary
all behavior-sensitive phases use that world
```

### Amend `families.md`

Define:

```text
MethodFamily / BoundMethodFamily = frozen
ordinary Family activation = live/current-world
```

### Amend `typed-interception.md`

Define:

```text
proxy selector shape = creation-time capability shape
target send behavior = invocation-time world
```

### Amend `methods.md`

Define exact Method/DynamicMethod handles as frozen implementation references across later publication.

---

## 6.2 Runtime architecture

### P0.1.1 Introduce canonical runtime world handle

Recommended conceptual form:

```rust
struct DispatchWorldId(u64);

struct DispatchWorld {
    id: DispatchWorldId,
    // immutable behavior indexes
}
```

The exact Rust shape may differ.

The world should own or reference one coherent set of:

```text
behavior classes/method tables
route-set descriptors/heads
conditional impl applicability products
finality
trait-provided executable behavior
world-sensitive generated proxy metadata
```

Do not make every component independently versioned if one canonical world can guard them.

### P0.1.2 Atomic publication

Implement a candidate/publish lifecycle:

```text
current world W
↓
build candidate W'
↓
validate:
    route coherence
    finality
    conditional metadata
    static compatibility
↓
if valid:
    atomically publish W'
else:
    preserve W
```

### P0.1.3 Capture world at send boundary

Every ordinary/live send should obtain one world token before behavior lookup.

No lookup helper may silently fetch a newer world midway through the same send.

### P0.1.4 World-scoped caches

Inventory and convert:

```text
ordinary method inline caches
negative lookup caches
route-arm caches
conditional applicability caches
Dynamic generic inference caches
proxy finality/synthesis caches
reflection effective-method caches
```

Every cache must be:

```text
world-owned
or keyed by world
or guarded by world generation
```

### P0.1.5 Static compatibility validator

Before publishing a new world without recompilation, validate that already-loaded/proven contracts remain sound.

Minimum compatibility checks:

```text
required selector coverage preserved
new route contract remains subtype-compatible
result covariance preserved
route monotonicity preserved
final/direct-binding assumptions remain guarded
```

If not:

```text
reject live publication
require restart/recompile
```

Do not attempt a half-hot-reload model in this phase.

---

## 6.3 Frozen/live behavior rules

Implement/test:

### Frozen

```text
Method
DynamicMethod
MethodFamily
BoundMethodFamily
BoundMethod
```

### Live

```text
ordinary send
ordinary Family activation
Proceed
forward(to)
proxy stub target send
```

A delayed `Proceed` invoked after a new world publication should use the new invocation-time world.

---

## 6.4 Tests

Required focused tests:

```text
WORLD-01 later send sees compatible new arm
WORLD-02 one send never mixes worlds
WORLD-03 failed candidate leaves old world active
WORLD-04 Method frozen
WORLD-05 MethodFamily frozen
WORLD-06 live Family sees new world
WORLD-07 delayed Proceed sees current world
WORLD-08 negative cache invalidates/guards
WORLD-09 direct-final cache invalidates/guards
WORLD-10 incompatible reload rejected
```

## Exit criteria

- one world token governs live dispatch;
- world publication is atomic;
- no behavior cache survives a world change unsafely;
- frozen/live callable semantics are explicitly tested;
- no route/proxy implementation uses ad hoc independent epochs.

---

# 7. Phase 2 — Conditional exact-receiver dispatch

## Scope

P0-01.

## Goal

Make conditional member availability and route-arm applicability depend on exact runtime specialization, not only nominal class.

---

## 7.1 Specification work

### Amend `surfaces.md`

Add explicit distinction:

```text
Surface(T, viewer)
    viewer-relative static/reflection proof surface

Effective(T_exact, world)
    executable runtime behavior
```

Add:

```text
COND-EXACT-RECEIVER
COND-ONE-AUTHORITY
COND-PROVEN-CARRIES-EVIDENCE
COND-DYNAMIC-GUARD
COND-GUARD-BEFORE-ROUTE
COND-ABSENT-IS-MISS
COND-VIEW-NOT-SELECTION
COND-CACHE-EXACT
```

### Amend `route-sets.md`

Refine `ROUTE-RECEIVER-FIRST`:

> The exact receiver specialization fixes the effective route set. The nominal class locates the candidate selector family/head.

Clarify `ROUTE-CONDITIONAL-GUARD` is applied before G inference and arm selection.

### Amend `typed-dispatch.md`

Define Dynamic conditional applicability as evaluation of precompiled canonical guards over the exact ground receiver specialization.

---

## 7.2 Semantic compiler work

### P0.2.1 Preserve canonical conditional domains

Reuse current:

```text
ConditionalDispatchSelection
ConditionalSelectedCallCapability
InherentImplSpecialization
```

or their future unified equivalents.

No P0 work should create a second source-condition representation.

### P0.2.2 Compile runtime guard recipes

Every conditional member/arm that may participate in Dynamic/runtime selection needs a runtime-safe applicability product.

It must:

```text
depend on exact receiver type arguments
depend on canonical conformance evidence/recipes
execute no arbitrary user code
produce deterministic yes/no for ground runtime inputs
```

### P0.2.3 Static send lowering

For proven conditional sends:

```text
checker selects capability
→ lowering carries capability/environment recipe
→ runtime materializes/uses it
```

Do not rerun proof search.

### P0.2.4 Dynamic send lowering/runtime

For Dynamic sends:

```text
exact receiver TypeId
→ candidate selector family
→ guard recipes
→ effective entry
```

The VM may evaluate guard recipes but must not reconstruct source impl domains.

---

## 7.3 Runtime cache changes

Conditional applicability cache key:

```text
world
exact receiver TypeId
selector/family
```

Do not key solely by runtime class.

Where route selection follows:

```text
world
exact receiver TypeId
selector
G
argument TypeIds
```

may be used.

---

## 7.4 Miss semantics

Implement:

```text
no effective selector after guard filtering
    → genuine terminal selector miss / dNU

effective selector exists, but no arm admits arguments
    → TypeError
```

This must remain true for one-arm and multi-arm selectors.

---

## 7.5 Reflection integration

Ground runtime surface reflection must consume the same canonical conditional applicability authority.

Required consistency check:

```text
static Surface(T, viewer)
==
runtime-reflected Surface(T, viewer)
```

for one semantic/world snapshot.

---

## 7.6 Tests

```text
COND-01 Box<Int> vs Box<String> same nominal class
COND-02 condition true on typed send
COND-03 condition false on typed send
COND-04 Dynamic true
COND-05 Dynamic false → dNU/miss
COND-06 unconditional fallback + conditional specialization
COND-07 two viewers; same runtime selection
COND-08 reflected surface agreement
COND-09 alternating exact receiver cache
COND-10 Family path
COND-11 MethodFamily path
COND-12 proxy/Proceed target path
```

## Exit criteria

- no conditional behavior is selected from nominal class alone;
- exact receiver specialization participates in runtime applicability;
- proven sends carry evidence rather than re-solve;
- Dynamic sends use canonical guard recipes;
- reflection agrees with static conditional surfaces.

---

# 8. Phase 3 — Dynamic generic route inference

## Scope

P0-07.

## Goal

Replace per-arm Dynamic generic inference with one deterministic set-level inference pass.

---

## 8.1 Specification work

### Amend `route-sets.md`

Delete/replace any wording equivalent to:

```text
try arms in canonical order
infer G per arm
first admitting arm wins
```

Ratify:

```text
DYN-G-SET-LEVEL
DYN-G-BEFORE-SELECT
DYN-G-ORDER-INDEPENDENT
DYN-G-OBSERVE
DYN-G-AGGREGATE
DYN-G-ONE-SUBSTITUTION
DYN-G-NO-BACKTRACK
DYN-G-SHARED-KERNEL
```

### Amend `typed-dispatch.md`

Define the aggregate algorithm.

---

## 8.2 Shared inference service

Create one semantic/runtime service conceptually:

```text
inferDynamicRouteGenerics(
    routeSet,
    exactRuntimeArgumentTypes,
    bounds,
    world
) -> G | entry failure
```

It must be used by:

```text
Dynamic send
Message#sendTo
MethodTable.resolveDynamic
Dynamic family invocation
proxy generic stub
```

---

## 8.3 Algorithm

### Step 1

Start from conditionally applicable arms only.

### Step 2

For each arm, structurally inspect its uninstantiated parameter templates.

Collect exact observations only where outer known structure matches.

Examples:

```text
List<T> vs List<Int> → T = Int
Set<T>  vs List<Int> → no observation
T       vs List<Int> → T = List<Int>
```

### Step 3

Aggregate each generic parameter:

```text
exactly one unique observation → use it
no observations               → use bound
conflicting observations       → use bound
```

Dispatchable trait bound fallback:

```text
T |= Tr → any Tr
```

No union synthesis.

### Step 4

Validate all uniform generic bounds.

### Step 5

Substitute the same `G` into every surviving arm.

### Step 6

Run ordinary least-arm selection.

No retry with alternate G.

---

## 8.4 Explicit edge cases

Document/test:

```text
bare T arm plus List<T> arm
nested generics
multiple type parameters
labeled packs
rest packs if supported
trait-bound fallback
conflicting inference
no inference
arm incompatible by outer constructor
conditional arm removed before observation
```

---

## 8.5 Cache

Cache:

```text
world
exact receiver TypeId
argument TypeIds
→ inferred G + selected arm + check plan
```

Do not include source arm order as semantic input.

---

## 8.6 Tests

```text
DG-01 reverse source order
DG-02 reverse canonical traversal order in test fixture
DG-03 unique observation
DG-04 no observation
DG-05 conflict
DG-06 trait-bound fallback
DG-07 incompatible arm contributes nothing
DG-08 conditional false before inference
DG-09 same G substituted everywhere
DG-10 no backtracking
DG-11 direct Dynamic == Message#sendTo
DG-12 direct Dynamic == proxy generic stub
DG-13 direct Dynamic == MethodTable.resolveDynamic
```

## Exit criteria

- exactly one `G` is produced per Dynamic generic send;
- arm order cannot alter `G`;
- route selection occurs only after substitution;
- all Dynamic reflective/proxy paths share the same inference kernel.

---

# 9. Phase 4 — Compositional Hash/key relation

## Scope

P0-02.

## Goal

Make Hash sound for Float-containing and other Hash-without-Eq composite keys.

---

## 9.1 Specification work

### Amend `core-traits.md`

Replace the global shortcut:

```text
≈ = == except numbers use SameValueZero
```

with a semantic Hash/key witness.

Ratify:

```text
KEY-EQUIVALENCE
KEY-EQUIVALENCE-LAW
KEY-HASH-AGREE
KEY-NUMERIC-SVZ
KEY-DATA-COMPOSES
KEY-HASH-WITNESS
KEY-EXISTENTIAL
KEY-NO-EQ-CONFLATION
```

Amend:

```text
HASH-AGREE
HASH-DATA
DERIVE-HASH
ANY-KEY-RELATION
```

### Amend `class-tower.md`

Separate:

```text
Data public structural ==
Data keyed equivalence
Data structural/key hash
```

Public `==` remains unchanged.

---

## 9.2 Decide witness representation

Preferred semantic architecture:

```text
Hash evidence {
    keyEquivalent
    keyHash
}
```

Possible user-facing implementations:

### Preferred first implementation

Keep `Hash` source syntax small and attach hidden canonical key-equivalence evidence to conformance.

### Fallback

If hidden evidence does not fit the conformance model, expose a `KeyEq` companion trait/capability.

Do not proceed with category guesses inside Map/Set.

---

## 9.3 Kernel numeric key witness

Implement one canonical numeric key relation:

```text
NaNs → one key class
+0/-0 → one key class
equal integral Int/Float/LargeInt representations → one key class
```

Implement one matching numeric key hash.

Refactor existing numeric `hash` if necessary so:

```text
numeric key equivalent ⇒ equal key hash
```

across all runtime numeric representations.

---

## 9.4 Data derivation

Compiler-derived Data Hash must generate/attach:

```text
component-wise keyEquivalent
component-wise keyHash
```

rather than ordinary structural `==`.

For exact Data/case mismatch:

```text
keyEquivalent = false
```

unless an explicit user key relation says otherwise.

---

## 9.5 Collection runtime convergence

Refactor:

```text
telos-core/src/primitive/ordered_hash.rs
```

from:

```text
if top-level numeric:
    SameValueZero
else:
    ==
```

to:

```text
obtain key witness
→ keyHash
→ candidate keyEquivalent
```

Map, Set and other keyed collection families should share that authority.

---

## 9.6 `any Hash`

Ensure existential Hash values carry sufficient witness metadata for:

```text
hash
heterogeneous key equivalence
```

No downcast-to-static-Self assumption may make `any Hash` unusable.

---

## 9.7 User-defined Hash

Define compile-time conformance rules:

```text
lawful Eq + explicit Hash
    may use Eq-derived key relation

Hash without Eq
    must provide/derive explicit key relation evidence
```

Compiler/runtime cannot accept “hash only” if collection semantics cannot compare keys lawfully.

---

## 9.8 Tests

```text
KEY-01 NaN/NaN
KEY-02 +0/-0
KEY-03 Int/Float
KEY-04 LargeInt/Float exact equal boundary
KEY-05 Data(Float NaN)
KEY-06 Data(+0) vs Data(-0)
KEY-07 nested Tuple/Record/Data
KEY-08 sum payload Float
KEY-09 any Hash heterogeneous
KEY-10 identity-derived class
KEY-11 custom Eq+Hash
KEY-12 custom Hash-without-Eq witness
KEY-13 transitivity/reflexivity property tests
KEY-14 keyEquivalent ⇒ same hash property tests
```

## Exit criteria

- no keyed collection decides equality from top-level runtime category;
- every Hash key has a canonical equivalence witness;
- Data composes the witness recursively;
- Float-containing Data keys are reflexive and hash-consistent;
- `any Hash` remains usable.

---

# 10. Phase 5 — Finality through proxy/protocol views

## Scope

P0-03.

## Goal

Prevent static view erasure from making final target behavior interceptable.

---

## 10.1 Specification work

### Amend `final-members.md`

Replace surface-only authority with:

```text
FIN-TARGET-EFFECTIVE
FIN-VIEW-CANNOT-ERASE
FIN-HANDLER-POTENTIAL
FIN-TRANSFORM-PRESERVES
FIN-PROXY-WORLD
```

### Amend `typed-interception.md`

Remove the rule:

```text
finality is read only from T::Surface
protocol target has no final entries
```

Replace it with:

```text
requested surface defines exposed API
exact target effective entry defines final bypass
```

---

## 10.2 Runtime proxy policy

For each proxy stub invocation:

```text
capture current world
resolve exact target effective entry
if final:
    bypass handler
else:
    invoke handler
```

This must work for targets typed as:

```text
nominal class
protocol
trait existential
structural surface
```

---

## 10.3 `Intercepted<S>` semantics

Treat it as:

```text
the type of calls that may reach the handler
```

not:

```text
a guarantee every surface route will reach the handler
```

Runtime finality can reduce the delivered subset.

No public type change is required solely for this rule.

---

## 10.4 Transformer validation

At `Proxy.transforming` creation:

1. inspect exact target effective entries in the creation/current world;
2. identify final entries;
3. verify mapped route preserves each final entry strongly enough for bypass;
4. reject construction otherwise.

Initial conservative rule:

```text
final route mapping must be semantically identical
```

Later relaxations may prove safe subtyping/equivalence.

---

## 10.5 World integration

Proxy finality policy must be world-valid.

Options:

```text
guard stub finality resolution by world on every call
or
cache finality by world
```

Do not permanently bake creation-time finality if target behavior is live.

---

## 10.6 Tests

```text
FIN-PX-01 concrete target final method
FIN-PX-02 upcast to protocol
FIN-PX-03 existential target
FIN-PX-04 handler never sees final
FIN-PX-05 final ordinary call still returns target value
FIN-PX-06 transformer identity-preserving final
FIN-PX-07 transformer incompatible final → creation failure
FIN-PX-08 stacked proxy
FIN-PX-09 world update changes effective finality safely
```

## Exit criteria

- no static view can erase finality;
- handlers never receive final target calls;
- transformer creation rejects incompatible mapping of final entries;
- proxy finality observes current world safely.

---

# 11. Phase 6 — Exact generated proxy reification

## Scope

P0-04.

## Goal

Keep proxy static attenuation while preserving exact runtime type reflection.

---

## 11.1 Specification work

### Amend `typed-interception.md`

Keep:

```text
Proxy.of(...) -> T::Surface
```

but replace:

```text
TypeDescriptor.of(proxy) = Surface(...)
```

with exact generated proxy runtime type semantics.

### Amend `reified-types.md`

Add a generated runtime type representation.

Preferred conceptual form:

```text
Generated(
    identity: GeneratedTypeIdentity,
    surface: SurfaceDescriptor
)
```

or deliberately widen `TypeConstructor` to include source-less generated runtime declarations.

Recommendation: explicit generated type identity.

### Amend `reflection.md`

Ensure:

```text
proxy.class
TypeDescriptor.of(proxy)
Behavior.hasInstance(proxy)
```

agree.

---

## 11.2 Runtime generated type identity

Define synthesis identity from stable synthesis inputs such as:

```text
requested proxy surface
viewing/authority context required by synthesis
stub shape
interceptor/transform mode where it changes class shape
world-sensitive structural inputs where necessary
```

Do not include target object allocation identity.

Many proxy objects may share one generated proxy class/type.

---

## 11.3 Reflection safety

Generated exact reflection may expose:

```text
generated class identity
safe stub surface
implementation kind ProxyStub
```

It must not expose:

```text
target object
interceptor instance
Proceed captures
private target members
```

Preserve capability attenuation by construction.

---

## 11.4 Membership semantics

Required:

```text
proxy is nominal target          → false
proxy is promised protocol       → true
proxy.class.hasInstance(proxy)   → true
TypeDescriptor.of(proxy)         → generated exact type
```

---

## 11.5 Cache integration

Generated proxy type/class cache must be:

```text
deterministic for equivalent synthesis inputs
world-safe where synthesis depends on behavior metadata
```

Do not force a new class per proxy instance.

---

## 11.6 Tests

```text
PX-TYPE-01 static return type is surface
PX-TYPE-02 exact descriptor is generated type
PX-TYPE-03 class/descriptor agreement
PX-TYPE-04 protocol membership
PX-TYPE-05 target nominal membership false
PX-TYPE-06 no target unwrap
PX-TYPE-07 class sharing for same synthesis inputs
PX-TYPE-08 distinct synthesis inputs produce distinct type where needed
```

## Exit criteria

- `REIFY-EXACT` remains true;
- proxy reflection no longer conflates static view and exact runtime type;
- class membership is coherent;
- attenuation remains enforced.

---

# 12. Phase 7 — Exact `Method.bind`

## Scope

P0-06.

## Goal

Ensure binding an exact Method remains exact.

---

## 12.1 Specification work

### Amend `methods.md`

Change:

```telos
Method<H,Sel,A>.bind(receiver)
    -> BoundMethod<H,Sel,A>
```

Add exact bound semantics.

### Amend `families.md`

Remove/replace alias equating `BoundMethod<H,Sel>` with whole-selector `BoundMethodFamily`.

Keep:

```text
MethodFamily.bind → BoundMethodFamily
```

### Amend `route-sets.md`

State:

```text
ROUTE-BOUND-METHOD applies only to BoundMethodFamily
exact BoundMethod never route-selects
```

---

## 12.2 Runtime representation

BoundMethod stores:

```text
receiver
exact Method/arm identity
captured environment if required
```

Activation:

```text
instantiate method G if generic
type/check args against exact A
invoke exact implementation
```

No selector lookup.

No route selection.

No subclass redispatch.

---

## 12.3 Reflection

Exact BoundMethod reifies as one Callable.

BoundMethodFamily can reify as route set/intersection as appropriate.

---

## 12.4 Tests

```text
BIND-01 broad exact arm + narrow runtime arg stays broad
BIND-02 BoundMethodFamily chooses narrow arm
BIND-03 generic Method binds exact A
BIND-04 subclass receiver does not redispatch
BIND-05 frozen exact bound method across world publication
BIND-06 reflection reports one callable arm
```

## Exit criteria

- `A` is never lost;
- exact bind and family bind are distinct types and runtime paths;
- bound exact Method never route-selects.

---

# 13. Phase 8 — Cross-feature integration

## Goal

Verify the seven P0 fixes as one architecture rather than as isolated passing tests.

---

## 13.1 Dispatch integration matrix

Test combinations:

```text
conditional receiver
× multi-arm route
× generic route
× Dynamic call
× world update
```

Examples:

```text
conditional specialized arm added in new world
Dynamic call infers one G after guard filtering
old MethodFamily stays frozen
live Family sees new route
```

---

## 13.2 Proxy integration matrix

Test:

```text
protocol-erased target
× final/nonfinal selector
× generic route
× conditional route
× world update
× ordinary interceptor / transformer
```

Must prove:

```text
exact target finality wins
generated proxy type remains exact
target route selection uses current world
proxy exposed selector set does not expand
```

---

## 13.3 Hash integration matrix

Test keys inside:

```text
Map
Set
other ordered hash collections
any Hash
nested Data
sum variants
generic wrappers
```

Use Float/NaN/zero/cross-number cases.

---

## 13.4 Reflection integration

Verify:

```text
surface reflection
MethodTable
Method/DynamicMethod
BoundMethod
proxy generated type
world-aware effective methods
conditional entries
route descriptors
```

all report semantics consistent with execution.

---

# 14. Phase 9 — Buildwork consistency rewrite

## Goal

Remove obsolete P0 wording and ensure no ratified document still encodes the rejected model.

## Required repository searches

### Conditional dispatch

Search for prose implying:

```text
nominal class alone fixes conditional members
runtime class method table is sole authority
viewer visibility changes runtime arm choice
```

### Dynamic G

Search for:

```text
try each arm
first arm
canonical order decides Dynamic generic inference
per-arm generic inference
```

### Hash

Search for:

```text
≈ is == except numbers
numeric top-level special case
structuralHash paired with ordinary structural ==
```

where those statements would imply non-compositional key equality.

### Proxy/finality

Search for:

```text
finality read from T::Surface
protocol has no final entries therefore interceptable
TypeDescriptor.of(proxy) is Surface
```

### Method.bind

Search for:

```text
BoundMethod<H,Sel> = BoundMethodFamily
bind -> BoundMethod<H,Sel>
```

### World model

Search for:

```text
global arm
linked arms
cache invalidation
behavior version
world
```

and confirm every behavior-changing path has one temporal model.

---

# 15. Phase 10 — Certification and closure

## 15.1 Specification certification

For each P0 invariant:

- identify owning document;
- verify no ratified contradiction remains;
- verify examples and type signatures agree;
- verify open questions no longer list resolved P0s.

## 15.2 Compiler/runtime certification

Required gate categories:

```text
semantic unit tests
runtime dispatch tests
reflection tests
collection/hash tests
artifact serialization/load tests
incremental/reload tests
proxy tests
benchmark sanity
```

## 15.3 Performance gates

Do not require final optimization before correctness, but record baseline and regressions for:

```text
ordinary one-arm send
multi-arm route send
conditional send
Dynamic generic route send
Map/Set lookup
proxy stub call
Method/BoundMethod invocation
world publication
```

Correctness implementation may initially use slower explicit checks.

Optimization begins only after invariants are pinned.

## 15.4 Artifact/cache compatibility

If DispatchWorld, generated proxy types, route metadata or key witnesses enter persisted artifacts:

- bump/version artifact schemas deliberately;
- reject stale incompatible artifacts;
- add roundtrip tests;
- ensure world-local runtime IDs are not serialized as stable semantic identity.

---

# 16. Recommended task breakdown

A practical implementation sequence:

## Milestone M1 — World authority

- ratify `DispatchWorld`;
- implement immutable world handle;
- make ordinary sends capture one world;
- convert behavior caches;
- test atomic publication.

## Milestone M2 — Exact receiver conditional behavior

- ratify conditional runtime rules;
- lower runtime guard recipes;
- exact receiver TypeId cache key;
- typed and Dynamic conditional dispatch;
- reflection agreement.

## Milestone M3 — Set-level Dynamic G

- ratify algorithm;
- implement shared inference service;
- wire direct Dynamic send;
- wire Message/proxy/reflection consumers;
- order-independence tests.

## Milestone M4 — Key equivalence

- ratify Hash/key witness;
- implement numeric canonical key relation/hash;
- implement Data derivation;
- refactor ordered hash collections;
- any Hash support;
- property tests.

## Milestone M5 — Proxy finality

- exact target current-world finality;
- protocol/existential erasure tests;
- transformer preservation checks.

## Milestone M6 — Proxy exact type

- generated type descriptor;
- proxy class/type coherence;
- safe reflection;
- generated type caching.

## Milestone M7 — Exact Method.bind

- new BoundMethod exact type;
- separate BoundMethodFamily;
- runtime exact binding;
- reflection and world tests.

## Milestone M8 — Integration/certification

- cross-feature test matrix;
- consistency searches;
- benchmarks;
- buildwork README/decision log update;
- final closure report.

---

# 17. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| World model spreads into too many caches | high | create one canonical `DispatchWorld` guard and audit every behavior cache |
| Conditional runtime guards become a second proof solver | high | lower canonical proof/applicability recipes; never reconstruct source constraints |
| Dynamic G algorithm becomes expensive | medium/high | correctness first; cache by exact receiver/arg TypeIds/world; optimize after semantics |
| Hash witness complicates trait object/existential layout | medium/high | prototype `any Hash` witness transport before freezing trait ABI |
| Proxy finality requires hidden target metadata | medium | enforce internally without exposing it through protocol reflection |
| Generated proxy type leaks implementation details | medium | exact generated identity is opaque; safe reflection exposes only proxy stubs |
| World-compatible reload rules are too strict | medium | prefer safe rejection; broaden only with dependency-aware invalidation later |
| Method/BoundMethod ABI churn | low/medium | fix before public exact-arm reflection is treated as stable |
| Persisted artifact format churn | high if deferred | version schemas in same milestone as new world/route metadata |

---

# 18. Non-goals

This P0 plan does **not** attempt to close unrelated audit findings such as:

```text
Never::Surface
trait variance
Bool/Nil tower placement
proxy allocation optimization
family private-authority delegation
From purity/totality
descriptor canonicalization P1/P2 work
ProjectIdentity
opaque Product reflection
```

Those remain separate workstreams unless a P0 implementation requires a narrowly-scoped prerequisite.

Do not expand P0 into general type-system cleanup.

---

# 19. Stop conditions

Implementation should stop and return to architecture if any of the following occurs:

1. exact receiver conditional behavior cannot be represented without rerunning the source solver at runtime;
2. a live world update cannot preserve already-compiled static call contracts;
3. `any Hash` cannot transport the required key-equivalence witness;
4. transformer finality cannot be enforced without violating its advertised type;
5. generated proxy exact type cannot coexist with existing membership/reification laws;
6. Dynamic set-level G produces order-dependent results;
7. exact BoundMethod cannot preserve Method arm identity without widening.

These are semantic blockers, not implementation inconveniences.

---

# 20. Completion criteria

The P0 program is complete only when all of the following hold.

## Dispatch

- every live send uses one `DispatchWorld`;
- exact receiver specialization governs conditional applicability;
- one Dynamic `G` is fixed before route selection;
- caches are world/exact-receiver safe;
- compatible newly linked arms affect later live sends;
- incompatible updates fail closed.

## Hash

- every Hash key has a canonical key-equivalence witness;
- key equivalence is an actual equivalence relation;
- key-equivalent values hash equally;
- Float-containing Data keys are correct;
- `any Hash` works.

## Proxy/finality

- protocol erasure cannot bypass final;
- ordinary handler never sees target-final calls;
- transforming proxy rejects incompatible final mappings;
- proxy exact reification returns generated type;
- proxy class/membership/reflection are coherent;
- no reflective target unwrap exists.

## Methods

- exact Method bind retains `A`;
- BoundMethod never route-selects;
- BoundMethodFamily remains the family abstraction;
- frozen exact handles remain frozen across worlds.

## Documentation

- all superseded P0 wording removed;
- invariants appear in owning ratified docs;
- README decision log updated;
- open questions no longer list resolved P0 items;
- implementation closure report points to passing evidence.

---

# 21. Recommended final deliverables

The P0 implementation program should end with:

```text
docs/work/history/buildwork/ratified/*
    amended normative documents

docs/work/history/buildwork/README.md
    new P0 decisions / supersessions

docs/implementation/BUILDWORK-P0/CHECKPOINT.md
    final status

docs/implementation/BUILDWORK-P0/P7-integration-certification/
    test evidence
    benchmark evidence
    consistency audit
    final walkthrough
    handoff
```

The final closure report should explicitly answer:

```text
1. What world does a send use?
2. What exact receiver identity controls conditional behavior?
3. How is Dynamic G fixed?
4. What relation does Hash mean for keys?
5. Can a protocol view intercept a final implementation?
6. What is TypeDescriptor.of(proxy)?
7. What exactly does Method.bind return?
```

If any answer depends on source order, viewer import order, runtime category guesses, or a second semantic solver, P0 is not closed.
