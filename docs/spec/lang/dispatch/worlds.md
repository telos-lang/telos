# Dispatch worlds and persistent proof stability

Status: **authoritative for Telos NEXT**, ratified 2026-11-16; compatibility retention reaffirmed 2026-11-29; amended 2026-11-30.

A DispatchWorld is one immutable published snapshot of behavior-sensitive
dispatch state. Live sends may observe newer worlds over time; typed
capabilities and loaded code may retain proofs established in older worlds.

This document owns the compatibility rules that make those two facts coexist.

The DispatchWorld architecture remains normative for compatibility. Potential
replacement by an immutable execution-image/no-latest-world model is explicitly
deferred to a separate architectural discussion and ratification; optimization
work must preserve the semantics specified here until that occurs.

## 1. World model

- **WORLD-IMMUTABLE.** A published DispatchWorld never changes in place.
- **WORLD-ATOMIC-PUBLISH.** A candidate world is formed and validated before it
  becomes current. Failure preserves the previous published world.
- **WORLD-SEND-LATEST.** Every new ordinary/live send captures the latest
  published world at its send boundary. For an ordinary target send, that
  boundary is after the receiver and all arguments have been evaluated exactly
  once, immediately before the first behavior-sensitive target resolution step.
  If operand evaluation publishes a newer world, the outer send captures that
  newer world. Nested sends during evaluation capture independently.
- **WORLD-ONE-SEND.** Every behavior-sensitive step of one send uses that same
  captured world: lookup, conditional applicability, generic fixing, route
  selection, access and activation. Nested sends are new sends and may capture
  newer worlds.
- **WORLD-OPERATOR-FRAME.** One bilateral expression captures a world after
  operand evaluation and retains it across both ordinary candidate sends,
  including fallback; independently initiated nested sends may use newer
  worlds. Candidate orchestration is owned by
  [bilateral operators](bilateral-operators.md).
- **WORLD-CACHE.** Behavior-sensitive caches are world-owned, world-keyed or
  guarded by a compatibility condition strong enough to make reuse sound.

## 2. Live, frozen and snapshot capabilities

Capability category determines how it observes worlds.

### Live virtual capabilities

`Family`, bound `UnboundFamily`, `AssociatedFamily`, handler requirement sends,
ordinary proxy target sends, explicit redirects and each `Proceed` activation
are live. Each activation begins a new send/associated activation and captures
the then-current world.

### Exact implementation capabilities

`Method`, `BoundMethod` and `DynamicMethod` retain the exact implementation
identity acquired in their acquisition world. Publication does not silently
replace that implementation. Ordinary sends executed by the implementation body
remain live unless separately captured.

### Snapshot capabilities

`UnboundFrozenFamily` and `FrozenFamily` retain the captured effective arm
inventory and implementation identities. They may route-select among that
inventory but do not discover arms published later.

### Generated proxy shape

A generated proxy/capability's exposed selector/route shape is frozen at
creation. Later publication may change compatible live handler/target behavior,
but cannot silently add or remove exposed stubs from that existing object.

- **WORLD-METHOD-FROZEN.** Exact implementation handles retain their acquired
  implementation identity.
- **WORLD-FAMILY-FROZEN.** Snapshot families retain their acquired arm
  inventory.
- **WORLD-FAMILY-LIVE.** Live family activation captures a fresh current world.
- **WORLD-PROCEED-LIVE.** Every Proceed activation starts a fresh live hidden-
  target send.
- **WORLD-PROXY-SHAPE.** Existing generated capability shape is fixed.

## 3. Persistent proof dependencies

Typed objects and loaded code can retain semantic proofs whose validity is
required by later live behavior.

Examples include:

- `T <: S` captured by a Proxy constructor;
- viewer-relative `T::Surface <: S::Requirements::Open` and certified
  closed result shape captured by attenuation;
- retained `P <: Q::Requirements::Open` and acquired-scope evidence
  captured by bound Family restriction;
- `I |= Intercept<S>` and transformer conformance captured by mediation;
- admitted transformed-surface and mapped-arm correspondence proofs;
- live Family receiver/surface compatibility;
- conditional-route certificates;
- loaded proven `Call<S>` recipes used by live code;
- continuation source-arm/result bounds;
- direct/final binding assumptions;
- authority/acquisition facts whose later activation relies on behavior
  remaining within the captured contract.

A proof that survives the operation in which it was established is a
**persistent proof dependency**.

## 4. WORLD-PROOF-STABLE

- **WORLD-PROOF-STABLE.** A newly published world that may be observed by an
  existing typed capability or already-loaded typed code must preserve every
  persistent semantic proof on which that capability/code's static contract
  depends.

Consequently, compatible publication must not cause a previously valid typed
activation to newly fail because:

- a required selector disappeared;
- a route no longer covers a statically proven pack;
- a more-specific arm widens the promised result;
- a required conformance disappeared or changed incompatibly;
- a conditional certificate became false without an appropriate guard;
- a live proxy target ceased satisfying the promised surface;
- a handler/transformer ceased satisfying its captured requirement contract;
- access required by a captured authority-bearing capability became invalid.

A typed capability does not silently degrade into an untyped checked operation
merely because the world changed.

- **WORLD-PROOF-NO-DEGRADE.** Incompatible publication cannot turn an
  already-proven typed activation into a later dNU, route `TypeError`,
  incompatible result or `AccessError` while preserving the same typed
  capability contract.

## 5. Publication strategies

The language requires the semantic effect of WORLD-PROOF-STABLE, not one
specific implementation.

An implementation may satisfy it by any combination of:

1. rejecting an incompatible candidate world;
2. requiring recompilation/restart before publication;
3. version-splitting behavior identities so old capabilities continue to
   observe a compatible lineage;
4. invalidating/deoptimizing/rebuilding dependent loaded code before exposing
   the candidate;
5. retaining an older compatible world for capabilities whose semantics require
   it.

What is not allowed is publishing first and discovering later, during an
otherwise typed activation, that a persistent proof has become false.

### Publication compatibility dependencies

The compiler, linker and runtime record sufficient *stable semantic*
dependency information for any typed proof that remains relevant beyond the
query that established it. This includes surface/route coverage, result
monotonicity, conditional and conformance facts, generated mapping provenance,
proxy/handler contracts, exact/snapshot lifetime, method acquisition scopes,
exported structural visibility proofs and direct-binding assumptions.

For a candidate world, publication validation identifies dependencies affected
by the changed semantic subjects. For each affected persistent fact, it proves
compatibility with the candidate or completes an allowed rejection, version
split, safe code invalidation/deoptimization, revalidation, or recompilation
strategy **before** a dependent typed activation can observe the new behavior.
A successful runtime checked call cannot silently replace an invalidated
persistent `Call<S>` proof. A guard must execute before stale optimized code
uses the assumption, not after a resulting miss, `TypeError` or `AccessError`.

The implementation may use stable fingerprints, dependency graphs or
completed semantic certificates, but may not treat process-local world IDs,
cache entries or authority tokens as portable proof identity. An artifact
loader revalidates relocated persistent facts before publishing executable
code, using the same semantic kernels rather than source-code fallback.

- **WORLD-PROOF-DEPENDENCIES-EXPLICIT.** Every world-sensitive persistent
  typed fact is represented by semantic dependencies or conservatively
  invalidated/rebuilt; no optimized or loaded typed path may depend on an
  unguarded invisible world assumption.
- **WORLD-PROOF-BEFORE-OBSERVE.** Compatibility/rebuild/invalidation of
  affected persistent facts finishes before a candidate world is observable
  to dependent typed execution.
- **WORLD-ARTIFACT-PROOF-READMIT.** Relocated artifact proof dependencies are
  validated against receiving-process semantics before the loaded behavior
  is published; portable proof identity never consists of raw world handles.

- **WORLD-PUBLISH-VALIDATES-PROOFS.** Candidate validation covers persistent
  proof dependencies known to the runtime/loader before publication.
- **WORLD-PROOF-REGISTERED.** Every persistent proof dependency is registered
  with the runtime/loader when it is established, exactly or as a conservative
  over-approximation (for example, all behavior of a holder). An unregistered
  dependency is an implementation defect, never a reason to skip validation.
  Behavior removal (module unload, a conditional contribution turning off,
  an arm withdrawn) is an ordinary candidate change: it is validated against
  registered dependencies and handled by one of the strategies above before
  exposure.
- **WORLD-STATIC-COMPAT.** Direct/static bindings are one special case of
  WORLD-PROOF-STABLE rather than the entire publication rule.

## 6. Event-local selected-arm evidence

Selected-arm evidence for one active send is world-local to the send that
created it. It remains valid for that mediation event because WORLD-ONE-SEND
freezes the relevant world for that send.

An escaped `Proceed` does not reuse the old selection decision. It retains the
source declared-arm contract and starts a new live target send. That new send
may select a more-specific arm, whose result remains within the retained source
result by route monotonicity plus WORLD-PROOF-STABLE.

- **WORLD-SELECTED-EVENT.** `Intercepted<S>` selection evidence belongs to one
  captured send world.
- **WORLD-PROCEED-RESELECTS.** Escaped continuations retain declared contract
  evidence, not a future target-selection decision.

## 7. Runtime `understands` refinement

The compiler-owned `x understands rhs` operator may be evaluated at runtime.
Its truth depends on the effective viewer-relative behavior in one
DispatchWorld.

A branch refinement produced by such a runtime predicate therefore carries an
implicit world witness/guard.

For an exact selector:

```telos
if x understands render(_) {
  x.render(node)
}
```

the dominated call may use the derived `Understands<render(_)>` evidence only
while:

```text
current behavior world == refinement world
```

or while a compatibility guard proves that the relevant resolution fact remains
valid.

For selector-pattern RHS, the same rule applies to
`UnderstandsPattern<P>` evidence.

If the world changes before a guarded use, an implementation may:

- re-evaluate the predicate/refinement;
- deoptimize to code that re-establishes the proof;
- use a compatibility certificate proving the fact persists.

It may not consume stale refinement evidence as if world identity were
irrelevant.

- **WORLD-REFINEMENT-GUARD.** Runtime behavior-derived flow evidence is guarded
  by the world in which it was established or by an equivalent compatibility
  certificate.
- **WORLD-REFINEMENT-REVALIDATE.** A changed world requires revalidation/deopt
  before the old refinement is used.
- **WORLD-UNDERSTANDS-SOUND.** Compiler-owned `understands` refinement remains
  sound across publication because the proof is world-guarded.

## 8. Reflection and descriptors

A descriptor may record world identity when the represented fact is
world-relative. Possessing such a descriptor does not pin authority or make a
world-dependent answer timeless.

Portable semantic identities—selectors, normalized callable contracts,
canonical type recipes—remain independent of process-local world IDs.

- **WORLD-DESCRIPTOR-RELATIVE.** Reflection results whose truth depends on
  effective behavior are associated with their observation world.
- **WORLD-ID-NOT-PORTABLE.** Process-local world identifiers are cache/guard
  state, not portable semantic identity.

## Invariants

| ID | Statement |
|---|---|
| WORLD-IMMUTABLE | published dispatch snapshots never mutate |
| WORLD-ATOMIC-PUBLISH | candidate validation precedes publication |
| WORLD-SEND-LATEST | each live activation captures the latest world |
| WORLD-ONE-SEND | one send uses one world for all behavior-sensitive phases |
| WORLD-PROOF-STABLE | newer observable worlds preserve persistent typed proofs |
| WORLD-PROOF-NO-DEGRADE | typed capabilities do not degrade into new runtime contract failures |
| WORLD-PROOF-REGISTERED | every persistent proof dependency is registered; removal is validated like any change |
| WORLD-METHOD-FROZEN | exact implementation handles retain acquired identity |
| WORLD-FAMILY-FROZEN | frozen families retain their captured arm inventory |
| WORLD-FAMILY-LIVE | virtual family activation is live |
| WORLD-PROCEED-LIVE | continuation activation starts a new live send |
| WORLD-PROXY-SHAPE | existing generated capability shape is frozen |
| WORLD-REFINEMENT-GUARD | runtime behavior refinements carry a world guard |
| WORLD-CACHE | behavior-sensitive caches are world-scoped/guarded |
