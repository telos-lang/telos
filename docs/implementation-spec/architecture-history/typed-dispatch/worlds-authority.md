# Dispatch-world and authority architecture

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative typed-dispatch architecture for Telos NEXT**, established 2026-11-16.

This document specifies implementation ownership for immutable behavior worlds,
persistent proof lifetime and dispatch authority. It composes the accepted
world and authority semantics; it does not redefine access rules or public
capability APIs.

Related owners:

- `../../lang/dispatch/worlds.md`
- `../../lang/dispatch/authority.md`
- `../../lang/dispatch/typed-callables.md`
- `../../lang/dispatch/checked-boundaries.md`
- `../../lang/dispatch/soundness.md`
- `behavior-kernel.md`
- `execution.md`

## 1. Three independent axes

The implementation must keep three facts distinct:

```text
viewer
    lexical module whose access rules are used to prove/observe

authority
    retained permission to invoke/observe a bounded non-public capability

declaration provenance
    semantic declaration context in which an arm/contract was defined
```

A fourth independent fact is the captured `DispatchWorld`, which chooses the
effective linked behavior visible to a live send.

None of these facts changes semantic selector/type identity.

- **ARCH-VIEWER-AUTHORITY-PROVENANCE-SEPARATE.** Viewer, retained authority and
  declaration provenance are distinct implementation inputs.
- **ARCH-WORLD-NOT-AUTHORITY.** Possessing or retaining a DispatchWorld handle
  does not grant access/reflection authority.
- **ARCH-AUTHORITY-NOT-TYPE-IDENTITY.** Authority does not manufacture a
  different type, selector, route or generated-type identity.

## 2. Immutable world object

A published `DispatchWorld` is an immutable root for behavior-sensitive
products.

Conceptually it owns or references:

```text
DispatchWorld {
    effective behavior maps
    effective exact/rest entries
    admitted route-set/arm inventories
    inheritance + trait/impl contribution resolution
    conditional guard products
    final/replacement metadata
    generated behavior definitions needed by the world
    world-safe dispatch acceleration products
    persistent-proof compatibility metadata
}
```

Canonical semantic types/selectors/declaration identities are referenced by the
world but are not owned semantically by it.

- **ARCH-WORLD-BEHAVIOR-SNAPSHOT.** A world is a snapshot of effective behavior,
  not a snapshot of the whole semantic type universe.
- **ARCH-WORLD-IMMUTABLE-ROOT.** Every behavior product reachable through a
  published world is immutable or versioned so that mutation cannot change the
  meaning of that published world.
- **ARCH-WORLD-SEMANTIC-REFERENCES.** World tables refer to canonical semantic
  identities; they do not redefine them.

## 3. Candidate construction and atomic publication

World publication is a transaction.

```text
current world W
      ↓
collect new declarations/contributions
      ↓
construct candidate W'
      ↓
link inheritance / trait / impl / generated behavior
      ↓
form exact/rest effective entries
      ↓
route-set admission + conditional validation
      ↓
persistent-proof compatibility validation
      ↓
all validation succeeds?
      ├─ no  → discard candidate; W remains current
      └─ yes → atomically publish W'
```

No thread, live capability or reflective observer may see a half-linked
candidate.

- **ARCH-WORLD-CANDIDATE-PRIVATE.** Candidate worlds are not observable as
  current executable behavior before validation completes.
- **ARCH-WORLD-PUBLISH-ATOMIC.** The current-world transition exposes either
  the old valid world or the complete new valid world.
- **ARCH-WORLD-FAIL-PRESERVES.** A rejected candidate cannot partially mutate
  the previous published world.

## 4. One world lease per live send

A live operation captures the latest published world at its operation boundary,
after receiver and argument evaluation and before behavior-sensitive target
resolution (WORLD-SEND-LATEST). Bilateral candidates use the retained operator
world rather than capturing independently.

The implementation then passes a logical **world lease** through every
behavior-sensitive phase of that send:

```text
capture W
  ↓
lookup / conditional applicability
  ↓
generic fixing
  ↓
route selection
  ↓
access/activation
  ↓
complete send
```

"Lease" is an architectural lifetime term; it does not prescribe reference
counting. A traced GC root, epoch token, arena guard or retained immutable
segment can implement the same semantics.

A nested ordinary send is a new send and therefore may capture a newer current
world.

- **ARCH-WORLD-LEASE-PER-SEND.** Every live send retains its captured world
  until all behavior-sensitive work for that send is complete.
- **ARCH-WORLD-NO-MID-SEND-REFRESH.** A helper inside a send cannot reread the
  global current world and silently switch generations.
- **ARCH-WORLD-NESTED-NEW.** A nested live send captures independently at its
  own boundary.

## 5. Capability world categories

Capability lifetime follows the accepted live/snapshot/exact split.

### Live operation capability

`Family`, bound live family activation, ordinary proxy target sends,
forwarding sends and each `Proceed` activation capture a fresh current world
when activated.

### Snapshot capability

`UnboundFrozenFamily`/`FrozenFamily` retain the effective arm inventory acquired
from their snapshot world. Later worlds do not add arms to that inventory.

### Exact implementation capability

`Method`, `BoundMethod` and `DynamicMethod` retain one acquired implementation
identity. They do not replace that implementation after publication.

- **ARCH-WORLD-LIVE-ACTIVATION.** Live virtual capability activation begins a
  new world lease.
- **ARCH-WORLD-SNAPSHOT-INVENTORY.** Snapshot capability state retains a frozen
  effective inventory independently of the current world.
- **ARCH-WORLD-EXACT-IMPLEMENTATION.** Exact implementation capabilities retain
  the acquired arm/implementation identity independently of later publication.

## 6. Retention and reclamation

World publication does not imply immediate destruction of the previous world.

An old world, world segment or implementation record remains physically alive
for as long as any observable state still needs it. Such state can include:

- an in-flight send world lease;
- a snapshot UnboundFrozenFamily inventory;
- an exact Method/DynamicMethod implementation record;
- a world-relative reflection snapshot whose semantics require the old world;
- deoptimization/revalidation metadata that still references the old world.

The implementation may retain whole worlds or factor immutable records into
shared arenas. The semantic requirement is reachability/lifetime safety, not
one ownership mechanism.

- **ARCH-WORLD-RETIRE-BY-REACHABILITY.** Publication alone never invalidates
  state still reachable from a valid send/capability/snapshot.
- **ARCH-WORLD-RECLAIM-REPRESENTATION.** GC, reference counting, epochs,
  persistent arenas or equivalent retention strategies are implementation
  choices when they preserve observable capability lifetime.
- **ARCH-WORLD-NO-DANGLING-HANDLE.** Exact/snapshot handles never retain raw
  pointers into storage that may be reclaimed while the handle remains valid.

## 7. Persistent proof dependencies

Some semantic facts outlive the query that proved them. They are **persistent
proof dependencies**.

Examples include:

```text
loaded Call<S> coverage
surface/subtype proof retained by generated capability shape
route result monotonicity used by Proceed
conditional guard/certificate assumptions
live family receiver/fragment compatibility
generated mapped-arm correspondence
exported structural surface proof with source/destination visibility context
exact Method acquired selector/holder/implementation scope
direct/final binding assumptions
captured authority bounded by a retained callable contract
```

The compiler/linker/runtime needs a representation of these dependencies
sufficient to test publication compatibility.

This representation can be a manifest, dependency graph, fingerprinted proof
product or a mixture. It is not required to expose proof objects to Telos
source.

- **ARCH-PROOF-DEPENDENCY-EXPLICIT.** Persistent typed facts that constrain
  later worlds are represented in a form publication validation can inspect or
  conservatively invalidate/rebuild.
- **ARCH-PROOF-NO-INVISIBLE-ASSUMPTION.** Optimized loaded code cannot rely on a
  world-sensitive semantic fact that publication machinery has no way to guard,
  invalidate or prove stable.

## 8. Publication compatibility

A candidate world observable by existing typed code/capabilities must preserve
their persistent contracts.

Architecturally, compatibility may be achieved by:

```text
reject candidate
version-split/retain old compatible lineage
invalidate + rebuild/deopt dependent code
require recompilation/restart
prove semantic compatibility
```

The chosen strategy may vary per dependency.

What is forbidden is publishing first and allowing an already-proven operation
to later degrade into a selector miss, route `TypeError`, incompatible result or
new `AccessError` while claiming the same typed contract.

- **ARCH-WORLD-COMPAT-BEFORE-EXPOSE.** Compatibility handling completes before
  affected typed consumers can observe the candidate world.
- **ARCH-WORLD-NO-PROOF-DEGRADE.** Published updates cannot silently turn
  persistent proven contracts into checked/failing contracts.
- **ARCH-WORLD-OPT-DEOPT.** An optimization may avoid becoming a permanent
  publication constraint only when a world guard can invalidate/deopt it
  before stale assumptions are consumed.

## 9. Runtime flow evidence

Behavior-derived runtime refinements such as `x understands ...` are
world-relative.

An optimized flow fact therefore carries either:

```text
origin DispatchWorld identity
```

or:

```text
compatibility certificate proving the relevant fact remains valid
```

Before consuming the refinement after a world transition, execution must
revalidate or deopt.

- **ARCH-WORLD-FLOW-GUARD.** Behavior-derived runtime flow evidence records a
  world/compatibility guard.
- **ARCH-WORLD-FLOW-NO-STALE.** Stale world-sensitive refinement evidence is
  never consumed as timeless type proof.

## 10. Authority acquisition

Authority enters first-class capability state only through an authorized
acquisition/construction boundary.

At acquisition, the implementation records opaque immutable provenance
sufficient to authorize the bounded future operation.

The provenance must describe the *authority domain*, not simply store a module
name and later pretend that naming the module is permission.

- **ARCH-AUTH-ACQUIRE-ONCE.** Capability authority is checked when the
  capability/implementation authority is acquired.
- **ARCH-AUTH-PROVENANCE-OPAQUE.** Captured provenance is runtime-private
  capability state and cannot be forged or reconstructed through descriptors.
- **ARCH-AUTH-PROVENANCE-IMMUTABLE.** Binding, moving, wrapping or storing a
  capability cannot replace its provenance with stronger authority.
- **ARCH-AUTH-DOMAIN-BOUNDED.** Captured authority is bounded by the represented
  operation/fragment/receiver/implementation contract.

## 11. Capability authority categories

The runtime architecture mirrors the accepted three authority categories.

```text
operation authority
    permits bounded live virtual invocation

frozen-family authority
    permits invocation/selection over one captured inventory

implementation authority
    permits invocation of one exact acquired implementation
```

These categories need not be represented by three public token types. They
must nevertheless remain distinguishable in internal capability state and
checked acquisition paths.

In particular, frozen-family authority sufficient to execute a hidden linked arm
through the snapshot does not automatically authorize extraction of that arm as
a standalone `DynamicMethod`.

- **ARCH-AUTH-CATEGORY-PRESERVED.** Operation, snapshot and implementation
  authority are not implicitly interchangeable.
- **ARCH-AUTH-EXACT-EXTRACTION-CHECKED.** Converting descriptive/snapshot state
  into an exact executable implementation handle runs the dedicated
  implementation-authority acquisition check.

## 12. Viewer-relative proof versus delegated authority

A viewer is an input to lexical access-relative proof/reflection. It is not a
transferable runtime capability by itself.

Thus:

```text
proof under viewer M
    ≠
authority token "M"
```

A bare protocol value does not acquire hidden private authority merely because
the compiler proved a structural relationship inside a privileged module.

If non-public behavior is intentionally delegated across that boundary, an
explicit authority-bearing capability carries bounded provenance.

- **ARCH-VIEWER-NONTRANSFERABLE.** Lexical viewer identity is not itself a
  delegable authority token.
- **ARCH-BARE-PROTOCOL-NO-AUTH.** Structural subsumption does not hide
  transferable private authority inside an ordinary protocol value.
- **ARCH-EXPLICIT-CAPABILITY-DELEGATION.** Cross-view non-public invocation
  authority is carried by an explicit identity-bearing capability.

## 13. Access failure and lookup

Dispatch identifies semantic behavior before interpreting access failure.

An inaccessible identified operation does not become:

```text
exact miss
rest fallback
different arm
doesNotUnderstand
```

merely to avoid the access rule.

The access check consumes the initiating/captured authority appropriate to the
operation; declaration provenance may be used for declaration-owned contract
tests, but it is not caller authority.

- **ARCH-ACCESS-NOT-LOOKUP-FALLBACK.** Failed access never causes semantic
  rediscovery of a different implementation.
- **ARCH-ACCESS-AUTHORITY-EXPLICIT.** Runtime access checks receive the
  applicable caller/capability authority explicitly rather than consulting an
  ambient "current privileged module".
- **ARCH-DECL-PROVENANCE-NOT-CALLER-AUTH.** Declaring-module provenance used by
  route contracts cannot be spent as arbitrary caller authority.

## 14. Proxy and continuation authority

Generated proxy/attenuation stubs capture only the creator authority needed for
their bounded hidden-target operation domain.

That authority is per capability instance/provenance, not part of the shared
generated type identity.

`Proceed` may spend that bounded authority on the hidden original target.
`forward(to:)` with an explicit third-party target cannot spend it; explicit
forwarding uses authority legitimate for that target.

- **ARCH-PROXY-AUTH-INSTANCE.** Generated type sharing never merges
  per-instance authority provenance.
- **ARCH-PROCEED-HIDDEN-AUTH.** Proceed carries only the bounded hidden-target
  continuation authority established by the proxy/stub.
- **ARCH-FORWARD-NO-DEPUTY.** Explicit redirect cannot reuse hidden-target
  creator authority on an arbitrary target.

## 15. Reflection and caches are not permission

Reflection projections may be viewer-sensitive. Cache storage may contain data
computed under strong authority.

Neither fact grants a later weaker operation permission to observe the data.

A safe cache either keys/guards on the relevant authority/viewer projection or
stores authority-neutral canonical facts plus performs projection at access.

- **ARCH-AUTH-CACHE-NONCAPABILITY.** Cache possession never serves as
  authorization.
- **ARCH-AUTH-PROJECTION-GUARDED.** Viewer-sensitive reflective data is exposed
  only after the current operation's authority/viewer is checked.
- **ARCH-AUTH-WORLD-HANDLE-NONCAPABILITY.** Holding an old/new world for
  lifetime purposes cannot be used to bypass reflection or invocation access.

## 16. Required implementation interfaces

Physical APIs are implementation-defined, but a conforming system needs
equivalents of:

```text
build_candidate_world(previous, contributions) -> candidate
validate_world(candidate, persistent_dependencies) -> compatible | reject/rebuild
publish_world(candidate) -> atomic current-world transition
capture_world() -> world lease
retain_exact_implementation(world/record, arm) -> exact capability state
retain_snapshot(world/records, fragment) -> snapshot capability state

acquire_operation_authority(viewer/context, fragment) -> provenance
acquire_implementation_authority(viewer/context, arm) -> provenance
authorize_activation(provenance, operation/target) -> allow | deny
project_for_viewer(canonical fact, viewer/authority) -> visible projection
```

None of these interfaces may redefine type, route or selector semantics.

## 17. Certification requirements

This slice is complete only when tests demonstrate at least:

1. candidate-world validation failure leaves the previous world byte-for-byte
   semantically usable;
2. a live send never observes entries from two different worlds;
3. a nested send can intentionally observe a newer world without changing its
   caller's already-active world;
4. exact Method/DynamicMethod handles remain invokable after compatible newer
   world publication;
5. UnboundFrozenFamily arm inventory does not grow after publication while live
   Family activation may observe compatible new behavior;
6. an old world/implementation cannot be reclaimed while an in-flight or exact
   capability still references it;
7. incompatible publication is rejected/revalidated before a persistent
   `Call<S>`/surface/continuation proof can fail at runtime;
8. runtime `understands` evidence deoptimizes/revalidates after relevant world
   change;
9. a bare protocol value cannot invoke private behavior merely because its
   conversion occurred in a privileged viewer;
10. a legitimately acquired authority-bearing capability can invoke exactly
    its bounded delegated operation from a weaker later viewer;
11. MethodDescriptor/MethodTable observation cannot be converted to executable
    implementation authority without the checked acquisition path;
12. privileged cache population and retained world handles cannot leak private
    reflection to a weaker viewer;
13. `Proceed` can use hidden-target authority while `forward(to:)` cannot apply
    that authority to an unrelated explicit target.
