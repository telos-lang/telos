# Typed-dispatch architecture verification

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.

Status: **authoritative certification requirements for the Telos NEXT typed-dispatch architecture**, established 2026-11-16.

This document defines the verification obligations that make the architecture
in this directory credible as an implementation contract. A successful unit
test, compiler build, benchmark, or artifact round-trip is not by itself
sufficient evidence. Typed dispatch crosses semantic typing, linking,
world publication, execution, reflection, capabilities, generated behavior and
portable artifact boundaries; certification therefore requires deliberate
cross-layer agreement tests.

This document does not redefine language semantics. Expected answers are owned
by the accepted language and compiler specifications.

Related owners:

- [architecture index](README.md)
- [global architecture invariants](invariants.md)
- [semantic kernel](semantic-kernel.md)
- [behavior kernel](behavior-kernel.md)
- [execution](execution.md)
- [worlds and authority](worlds-authority.md)
- [reflection and reification](reflection-reification.md)
- [generated behavior](generated-behavior.md)
- [artifact boundary](artifacts.md)
- [dispatch soundness](../../../spec/lang/dispatch/soundness.md)
- [route sets](../../../spec/lang/dispatch/route-sets.md)
- [checked boundaries](../../../spec/lang/dispatch/checked-boundaries.md)
- [worlds](../../../spec/lang/dispatch/worlds.md)
- [runtime typing reflection](../../../spec/lang/reflection/runtime-typing.md)
- [compiler artifact](../../../spec/compiler/telosc.md)

## 1. Verification model

Architecture verification has six complementary layers.

| Layer | Purpose |
|---|---|
| specification closure | prove that rule ownership, links, terminology and active invariants are non-contradictory |
| semantic differential | compare independent consumers of the same semantic kernel on identical canonical inputs |
| runtime differential | compare ordinary execution, checked execution, reflection and capabilities on equivalent calls |
| lifetime/authority | force world changes, capability escape and weaker-view use to test temporal and authority invariants |
| artifact differential | compare source-built and source-free artifact-built semantic/runtime results across fresh processes/stores |
| performance/representation | demonstrate that representation freedom actually permits the required no-allocation hot paths without semantic drift |

A slice is architecturally **implemented** only when its required semantic
products exist. It is architecturally **certified** only when the applicable
cross-layer tests below pass.

- **ARCH-VERIFY-CROSS-LAYER.** Certification compares distinct architectural
  consumers of the same semantic fact; isolated happy-path unit tests are not
  sufficient.
- **ARCH-VERIFY-NEGATIVE.** Every boundary with a fail-closed rule has at least
  one negative test proving that malformed, stale, inaccessible or
  semantically unsupported input is rejected at the specified boundary.
- **ARCH-VERIFY-NO-IMPLEMENTATION-ORACLE.** A test must not declare success
  merely because two paths call the same buggy helper. Where practical,
  expected results are derived from independently constructed source/semantic
  fixtures or checked invariants.
- **ARCH-VERIFY-DETERMINISTIC.** Semantic certification must not depend on wall
  time, hash-map iteration, allocation address, cache warmth or concurrent
  scheduling accidents.

## 2. Specification closure gate

Before implementation certification, the accepted specification corpus and this
architecture directory must pass static documentation checks.

At minimum:

1. every `ARCH-*` rule ID has exactly one owning definition in this directory;
2. architecture pages do not redefine language-rule IDs such as `ROUTE-*`,
   `SURF-*`, `WORLD-*`, `AUTH-*`, `REFL-*`, `MTH-*` or `SOUND-*`;
3. every relative Markdown link resolves on the target branch;
4. every architecture page names its accepted semantic owners;
5. no active architecture page depends normatively on retired buildwork;
6. contradictory active owner documents are a gate failure, not a request for
   implementation judgment;
7. the architecture contains no normative resurrection of withdrawn concepts
   such as an open-ended sacred-selector registry, finality-based mediation
   bypass, or `Dynamic` as a fabricated proper runtime type descriptor.

- **ARCH-VERIFY-RULE-ID-UNIQUE.** Architecture rule IDs are globally unique
  within `docs/spec/arch/typed-dispatch`.
- **ARCH-VERIFY-OWNER-EXPLICIT.** Every architectural semantic dependency names
  the accepted owning specification rather than relying on historical prose.
- **ARCH-VERIFY-CONTRADICTION-BLOCKS.** A detected contradiction between active
  accepted owners blocks certification until the semantic owners are
  reconciled.
- **ARCH-VERIFY-BUILDWORK-NONAUTHORITY.** Retired/non-normative buildwork may be
  used for migration history but cannot supply an expected semantic answer.

## 3. Canonical type formation tests

Every subsystem capable of constructing semantic type composites must be tested
against the canonical formation authority.

Required producers include, where applicable:

- source elaboration/checking;
- generic instantiation;
- runtime reification;
- reflection descriptor reconstruction;
- generated type synthesis;
- artifact relocation;
- static-evaluation/type-level construction.

For representative canonical forms, construct semantically identical inputs
through multiple producers and compare the resulting semantic identities or
semantic equivalence as appropriate.

Coverage must include at least:

```text
applied nominal types
tuples
records
unions
intersections
callable contracts
route-set type forms
surface/protocol forms
exact variants
generic parameter/binder references
generated semantic types
```

Tests must include order-insensitive inputs where the owning type algebra
normalizes order and order-sensitive inputs where source/semantic order is
meaningful.

- **ARCH-VERIFY-FORMATION-ONE.** All semantic type producers enter the same
  canonical formation/normalization authority.
- **ARCH-VERIFY-FORMATION-NO-RAW.** No producer can publish a raw composite that
  compares differently solely because it bypassed canonical formation.
- **ARCH-VERIFY-FORMATION-ORDER.** Canonical unordered forms are independent of
  discovery/hash-map order while semantically ordered forms retain their
  required order.

## 4. Static/runtime relation parity

The central differential gate compares the compiler's canonical relation with
runtime relation/reflection over the same **admitted ground** semantic types.

For every generated test pair `A, B` within the supported ground fragment:

```text
compiler_relation(A, B, context)
    ==
runtime_relation(reify(A), reify(B), equivalent context)
```

where the context includes viewer and captured world only when the owning
semantic question is context-sensitive.

The matrix must cover:

- nominal inheritance;
- trait/protocol-related forms;
- declared variance;
- tuple/record/pack shapes;
- unions/intersections;
- callable variance and generic binders;
- surfaces including exact and symbolic-rest entries;
- route-set subtyping;
- exact variants;
- generated types;
- recursive protocols/types admitted by the regularity rules.

Expected negative cases matter as much as positive cases.

- **ARCH-VERIFY-RELATION-PARITY.** Runtime and compiler relation adapters return
  the same semantic verdict for equivalent admitted-ground queries.
- **ARCH-VERIFY-RELATION-CONTEXT.** Viewer/world-sensitive parity uses the same
  semantic context; a context-free result is compared only when independence
  has been established.
- **ARCH-VERIFY-RELATION-NO-UNKNOWN.** Runtime admitted-ground relation tests
  produce the required Boolean answer rather than an implementation-specific
  unknown/deferred state.
- **ARCH-VERIFY-SYMBOLIC-DEFERRED-SEPARATE.** Compiler tests distinguish
  unresolved symbolic proof state from runtime semantic truth; a symbolic
  Deferred result is never serialized/reified as a third runtime subtype
  verdict.

## 5. Runtime membership parity

For every supported runtime representation category, construct values whose
exact semantic types exercise:

- non-generic objects;
- generic nominal objects;
- immediate values;
- product/data values;
- nullary and payload variants;
- closures/callable values;
- generated proxies/capabilities.

For each value `v` and target type `T`, compare:

```text
source/compiler expectation for typeof(v) <: T
runtime is/membership result
Narrow<T> result where applicable
checked-boundary membership check
TypeDescriptor.of(v) relation query where representable
```

- **ARCH-VERIFY-MEMBERSHIP-ONE.** `is`, Narrow, checked boundaries and
  descriptor relation queries consume one canonical membership relation.
- **ARCH-VERIFY-RUNTIME-TYPE-EXACT.** Runtime generic/variant/generated identity
  recovers enough semantic metadata to distinguish all type-system distinctions
  required by the accepted relation.
- **ARCH-VERIFY-NO-CLASS-INFERENCE.** Tests whose erased/runtime class names
  coincide but semantic generic arguments differ must still recover different
  exact semantic types when the type system distinguishes them.

## 6. Route admission and static coverage parity

For each admitted multi-arm route fixture, establish:

1. its effective arm domains;
2. the static argument atoms covered by `Applies`;
3. the expected `ResultFor`;
4. representative runtime argument values for every covered atom;
5. representative negative values outside the admitted call domain.

The runtime-selected arm for every covered value must be one of the statically
legal descendants and its result contract must be a subtype of the static
result.

Fixtures must include:

- simple specificity chains;
- disjoint arms;
- explicit meet arms;
- generic route sets;
- inherited/shadowed arms;
- applicable trait/impl contributions;
- conditional contributions;
- exact and rest-backed selectors.

- **ARCH-VERIFY-COVERAGE-SELECTION.** Static route coverage and runtime
  least-arm selection agree on every tested admitted atom/value.
- **ARCH-VERIFY-RESULT-MONOTONE.** Every runtime-selected specialization under a
  proven static atom remains within the static caller result contract.
- **ARCH-VERIFY-ROUTE-NEGATIVE.** An existing selector with no admitting arm is
  reported as the specified route type failure, never converted into selector
  miss/dNU.
- **ARCH-VERIFY-ADMISSION-REJECTS-AMBIGUITY.** Unordered overlapping arms
  without the required meet cannot enter a published executable route set.

## 7. Generic fixing parity

For generic route fixtures, compare static, Dynamic and reflective resolution.

Required cases include:

- explicit `G`;
- statically inferred `G`;
- Dynamic operation with no fixed `G`;
- Message carrying fixed `G`;
- Message with no fixed `G` sent to a generic destination;
- MethodTable/DynamicRoute fixed-G resolution;
- Dynamic reflective resolution.

Verify that:

```text
fix/infer G
    occurs once
then the same fixed G
    is substituted through every candidate arm
then least-arm selection occurs
```

- **ARCH-VERIFY-G-ONCE.** No execution/reflection path re-infers an
  already-fixed route generic state.
- **ARCH-VERIFY-G-SAME-SELECTION.** Given the same fixed `G`, direct,
  checked and reflective resolution select the same logical arm.
- **ARCH-VERIFY-G-NO-RESULT-INFER.** Changing only contextual expected result
  cannot alter route generic inference or selected arm.

## 8. Exact/rest resolution parity

A focused matrix must test exact-selector and symbolic-rest behavior.

For each fixture:

- enumerate reflected declarations;
- verify a rest declaration appears once;
- perform exact lookup;
- perform exact-plus-rest resolution for several exact incoming selectors;
- compare direct send, Dynamic send, MethodTable/DynamicRoute resolution,
  Family activation and proxy stub behavior.

Required properties:

- exact lookup precedes rest;
- exact selector identity is preserved;
- resolving a rest declaration specializes the call contract without creating a
  new source declaration identity;
- reflection does not infinitely enumerate accepted selectors.

- **ARCH-VERIFY-REST-ONCE.** Symbolic rest declarations have one declaration/
  reflection identity.
- **ARCH-VERIFY-REST-EXACT-CALL.** Every resolved call retains the caller's exact
  selector.
- **ARCH-VERIFY-REST-CONSUMER-PARITY.** All dispatch/reflection/capability
  consumers use the same exact-first/rest-second resolution.

## 9. Direct versus reflective route resolution

For equivalent receiver/selector/`G`/argument semantic types, compare:

```text
ordinary direct syntax
typed Any#send
Dynamic receiver send
Message#send(to:)
live Family activation
DynamicRoute.resolve
DynamicRoute.resolveDynamic
MethodTable.resolve
MethodTable.resolveDynamic
```

The paths need not have the same checked/proven outer result behavior, but the
operation resolution and selected logical arm must agree once supplied
equivalent semantic inputs.

- **ARCH-VERIFY-RESOLUTION-PARITY.** All route consumers select the same logical
  arm for equivalent operation facts.
- **ARCH-VERIFY-CHECKED-OUTER-DISTINCT.** A checked consumer may additionally
  enforce caller-result/authority checks without changing the route-selection
  answer.
- **ARCH-VERIFY-REFLECTION-NO-SECOND-ALGORITHM.** Reflective resolution cannot
  pass certification using a separately evolved overload algorithm.

## 10. Method identity and route-head separation

Construct multi-arm routes whose decision-tree/head representation changes
without changing logical declarations, for example by:

- cache warmup;
- decision-tree rebuild;
- insertion of a new compatible more-specific arm in a newer world;
- alternate code-generation strategy.

Verify that:

- MethodDescriptor identity remains attached to logical arms;
- exact Method/DynamicMethod acquisition identifies one logical arm;
- a physical route head/trampoline has no independently reflected Method;
- canonical reflected ordering changes only when the semantic arm set changes,
  not when the physical decision tree is rebuilt.

- **ARCH-VERIFY-HEAD-NONIDENTITY.** Route-head representation changes do not
  change logical Method identity.
- **ARCH-VERIFY-METHOD-ONE-ARM.** Exact Method handles always retain one
  implementation arm and never become route-head handles.
- **ARCH-VERIFY-TRAMPOLINE-HIDDEN.** Shared generated trampolines cannot appear
  as extra reflected Methods.

## 11. Proven versus checked boundary gate

Every core checked boundary named by
`../../lang/dispatch/checked-boundaries.md` needs at least one successful and
one failing certification case.

For a proven send, verify that runtime route specialization alone does not add a
redundant outer result check or a new route failure.

For checked paths, verify:

- caller `Sel/G/A/R` remains intact;
- argument/entry checks happen at the boundary;
- the selected arm does not rewrite caller `A/R`;
- an unproven result relationship is checked before typed delivery;
- success does not create persistent `Call<S>` proof.

- **ARCH-VERIFY-BOUNDARY-CATALOGUE.** Every accepted erased-to-typed core
  boundary has explicit runtime tests.
- **ARCH-VERIFY-PROVEN-NO-DEGRADE.** A valid proven call does not acquire
  checked-only failure modes while its persistent proof is valid.
- **ARCH-VERIFY-CHECKED-RESULT.** A checked implementation returning outside the
  caller result contract fails before the value enters proven code.
- **ARCH-VERIFY-SITE-ARM-SEPARATE.** Selected-arm narrowing never mutates caller
  call-site evidence.

## 12. DispatchWorld atomicity and one-world-per-send

Publication tests must be able to pause a send between behavior-sensitive
phases while attempting to publish a new world.

Required scenarios:

1. start send in `W0`, publish compatible `W1`, finish send;
2. start send in `W0`, make nested send after `W1` publication;
3. construct invalid candidate `Wbad` and force validation failure;
4. race cache warmup/rebuild with publication.

Expected behavior:

- the outer send uses `W0` for all its behavior-sensitive phases;
- the nested send may use `W1`;
- `Wbad` never becomes partially visible;
- cache activity cannot splice entries from different worlds.

- **ARCH-VERIFY-WORLD-ONE-SEND.** A live send never resolves/guards/selects
  across two world snapshots.
- **ARCH-VERIFY-WORLD-NESTED-FRESH.** A nested live send may independently
  capture the newer published world.
- **ARCH-VERIFY-WORLD-ATOMIC-FAIL.** Failed candidate validation preserves the
  old current world and its executable behavior.
- **ARCH-VERIFY-WORLD-CACHE-SAFE.** A cache hit cannot bypass the captured
  world's semantic eligibility.

## 13. Persistent proof stability

Create typed capabilities/code under `W0`, then attempt updates that would
invalidate each retained proof category.

The matrix should include at least:

- required selector removed;
- static route coverage narrowed;
- more-specific result widened;
- conformance removed/changed;
- conditional proof invalidated;
- proxy/attenuation promised surface no longer satisfied;
- handler requirement no longer satisfied;
- access required by captured capability removed;
- direct-binding assumption invalidated.

The candidate update must be rejected, version-split, or trigger the specified
rebuild/deoptimization/recompilation strategy **before** dependent typed
activation observes the incompatible state.

- **ARCH-VERIFY-PERSISTENT-PROOF.** Every world-sensitive persistent proof
  category has a publication incompatibility test.
- **ARCH-VERIFY-PROOF-BEFORE-OBSERVE.** No test may pass by detecting stale
  proof only after a typed activation has already failed.
- **ARCH-VERIFY-OPT-DEOPT-BEFORE-USE.** Optimized assumptions guarded instead of
  made persistent are invalidated/deoptimized before stale use.

## 14. Live, snapshot and exact capability lifetime

Acquire in `W0`:

```text
Family
UnboundFrozenFamily
Method
DynamicMethod
BoundMethod variants
generated Proxy/Capability
Proceed
```

then publish compatible `W1` adding/changing behavior within the accepted
persistent-proof constraints.

Verify:

- live Family activation uses `W1`;
- UnboundFrozenFamily retains its `W0` arm inventory;
- exact Method/DynamicMethod executes its acquired implementation;
- existing proxy generated shape does not gain new selectors;
- later handler/target/proceed sends can observe `W1` where live;
- old storage remains alive until every frozen/exact/in-flight reference dies.

- **ARCH-VERIFY-CAPABILITY-LIFETIME.** Live/snapshot/exact capability categories
  observe worlds according to their accepted category.
- **ARCH-VERIFY-OLD-WORLD-RETAINED.** Reclamation never leaves exact/snapshot or
  in-flight state pointing into retired storage.
- **ARCH-VERIFY-PROXY-SHAPE-FROZEN.** World changes do not mutate the selector/
  rest shape of an existing generated capability.

## 15. Runtime `understands` world guarding

For runtime `x understands rhs`:

1. establish true refinement in `W0`;
2. publish a compatible/new world that changes the relevant surface fact or
   invalidates the exact guard;
3. attempt to consume the dominated optimized proof.

The implementation must re-evaluate, deoptimize, or prove compatibility before
using the old evidence.

- **ARCH-VERIFY-UNDERSTANDS-WORLD.** Behavior-derived flow evidence cannot be
  consumed after a relevant world change without guard validation.
- **ARCH-VERIFY-UNDERSTANDS-SEALED.** User-defined same-named methods cannot
  fabricate compiler-owned `understands` flow evidence.

## 16. Viewer and authority separation

Authority tests must distinguish lexical observation from delegated capability
possession.

Required cases:

- public code structurally sees only public surface;
- privileged module sees a private entry;
- bare protocol value crosses to weaker module;
- Family/Proxy/Method capability legitimately capturing private authority
  crosses to weaker module;
- weaker module receives a privileged descriptor/cache entry;
- runtime code holds an old privileged DispatchWorld reference.

Expected properties:

- bare structural subsumption does not transfer private authority;
- legitimate capability possession permits exactly its captured fragment;
- descriptor/cache/world possession grants no new authority;
- moving/binding/wrapping capability cannot widen its domain.

- **ARCH-VERIFY-VIEWER-NOT-AUTHORITY.** Naming/retaining a viewer or world does
  not authorize an operation.
- **ARCH-VERIFY-BARE-NO-DELEGATION.** Bare protocol values cannot smuggle
  private invocation capability across a viewer boundary.
- **ARCH-VERIFY-CAPABILITY-DELEGATION.** Explicitly acquired authority-bearing
  capabilities remain usable for exactly their bounded delegated operations.
- **ARCH-VERIFY-CAPABILITY-NO-EXPAND.** Ordinary capability transformations
  cannot widen selector, receiver or implementation authority.

## 17. Descriptor versus executable authority

For publicly/privately observable methods:

1. obtain `MethodDescriptor`;
2. reconstruct/copy/equal/hash/store it;
3. enumerate through `MethodTable`;
4. attempt exact acquisition from authorized and unauthorized viewers;
5. narrow an acquired `DynamicMethod` to typed Method.

Verify that metadata operations never invoke the implementation and
unauthorized acquisition fails despite complete descriptive knowledge.

- **ARCH-VERIFY-DESCRIPTOR-NO-EXECUTION.** Method/route descriptors cannot be
  invoked or converted to executable authority without the acquisition
  boundary.
- **ARCH-VERIFY-ACQUISITION-AUTHORITY.** Exact Method acquisition checks the
  bounded implementation authority independent of descriptor observability.
- **ARCH-VERIFY-TYPED-NARROW-SAME-CAPABILITY.** DynamicMethod-to-Method narrowing
  refines one already-acquired exact capability rather than reacquiring another
  implementation.

## 18. Reflection projection and wrapper independence

Exercise reflection with:

- descriptor cache cold/warm;
- wrapper eviction/recreation;
- arena-backed versus materialized pack/view representations where available;
- viewer/world-specific SurfaceDescriptor queries;
- MethodTable snapshot queries.

Verify identical semantic content/equality according to the owning public value
semantics.

A SurfaceDescriptor observed in `W0` stays frozen; a later query in `W1`
may return a new compatible observation without changing type identity.

- **ARCH-VERIFY-DESCRIPTOR-RECREATE.** Wrapper cache eviction/recreation cannot
  change denotation or semantic relation results.
- **ARCH-VERIFY-SURFACE-SNAPSHOT.** Already-observed surface reflection is
  immutable across later world publication.
- **ARCH-VERIFY-REFLECTION-VIEW-SAFE.** Arena/slice-backed views preserve public
  immutability and lifetime.
- **ARCH-VERIFY-REFLECTION-CACHE-AUTH.** Privileged cached metadata cannot leak
  through weaker viewer projection.

## 19. Generated proxy identity

Create multiple generated proxies with:

- same synthesis recipe, different target instances;
- same recipe, different handler instances;
- same recipe, different legitimate authority provenance;
- distinct source/exposed surfaces;
- distinct `FA`/`FR` transformation recipes;
- changed generated-stub ABI discriminator.

Verify identity/equality according to the generated-type owner.

The same generated type must not merge per-instance captures.

- **ARCH-VERIFY-GENERATED-RECIPE-ID.** Equivalent generation recipes produce
  the owning semantic identity result independent of target/handler allocation.
- **ARCH-VERIFY-GENERATED-CAPTURES-NONIDENTITY.** Target, handler, authority and
  current world do not accidentally participate in shared generated type
  identity.
- **ARCH-VERIFY-GENERATED-ABI-IDENTITY.** Semantic generated-stub ABI changes
  invalidate/rekey generated-type recipes where required by the owner.

## 20. Generated logical arms versus physical trampolines

Use a proxy with a multi-arm selector and a rest-capable route.

Verify:

- one physical exact trampoline may service all exact-route arms;
- one rest trampoline represents the symbolic declaration;
- reflection exposes each logical generated arm once;
- selected `Arm` evidence identifies the logical arm;
- no MethodDescriptor corresponds solely to a trampoline/head;
- rest-resolved calls retain the concrete exact selector.

- **ARCH-VERIFY-GENERATED-LOGICAL-ARMS.** Logical arm identity survives physical
  code sharing.
- **ARCH-VERIFY-GENERATED-REST.** Rest support remains finite/symbolic while
  exact call evidence stays exact.

## 21. Reserved-root locality and finality

For generated proxies/capabilities, explicitly test every reserved root selector
owned by the accepted surface specification plus compiler-owned `is`, `===`
and `understands`.

Verify the operation observes the generated receiver and cannot unwrap/reach
hidden target behavior through generated stubs.

Separately, expose a non-reserved **final** target route through a proxy and
verify it still enters mediation.

- **ARCH-VERIFY-ROOT-LOCAL.** Reserved/compiler-owned root behavior is local to
  the generated receiver according to the accepted surface rules.
- **ARCH-VERIFY-NO-SACRED-REGISTRY.** Routability is derived from accepted root
  rules; no hidden VM registry changes behavior for an extra selector.
- **ARCH-VERIFY-FINAL-MEDIATED.** Non-reserved final behavior is mediated and
  never bypasses interception solely because it is final.

## 22. Interception Site/Arm contract

For proven and checked interception sites, verify:

```text
Site::Sel == Arm::Sel
Site::Generics == Arm::Generics
Invocation.arguments : Arm::Arguments
Invocation.message.arguments : Site::Arguments
Invocation.message result contract : Site::Result
```

For proven sites, verify `Arm::Result <: Site::Result`.
For checked sites, deliberately choose an arm result/caller-result relationship
requiring the outer runtime result check and confirm no false proof is exposed.

- **ARCH-VERIFY-INTERCEPT-SITE-ARM.** Interception preserves initiating caller
  evidence separately from selected-arm declaration evidence.
- **ARCH-VERIFY-INTERCEPT-CHECKED.** Checked interception retains the caller
  result barrier rather than fabricating the proven-site theorem.
- **ARCH-VERIFY-INTERCEPT-NO-UNTYPED-MESSAGE.** Handler delivery does not route
  through dNU or an untyped Message representation.

## 23. Proceed and forwarding authority

Construct a proxy using creator-private authority and exercise:

- `proceed()`;
- escaped `Proceed` called later;
- explicit `forward(to: original-or-authorized-target)`;
- explicit `forward(to: unrelated-target)` whose same selector exists but is
  inaccessible to the handler.

Expected:

- Proceed may use bounded hidden-target creator authority;
- each Proceed activation is a fresh live target send;
- explicit forward uses authority legitimate for the explicit target;
- hidden-target creator authority cannot be spent on the unrelated target.

- **ARCH-VERIFY-PROCEED-LIVE.** Proceed reselects live while retaining source
  selector/`G`/argument/result contract.
- **ARCH-VERIFY-PROCEED-AUTH.** Hidden-target continuation authority remains
  bounded to the represented target operation.
- **ARCH-VERIFY-FORWARD-NO-DEPUTY.** Explicit forwarding cannot turn a proxy
  into a confused deputy for creator-private authority.

## 24. Transformation correspondence

For transforming proxies, create source route sets whose mapped argument types
would select a different source arm if the implementation incorrectly attempted
source selection before lowering.

The correct sequence must be observable:

```text
select exposed mapped arm
→ obtain Source from retained MappedArmOf derivation
→ handler lowers/reconstructs source arguments
→ Proceed performs live source-target send
```

Also test a mapping that collapses previously disjoint domains; generated
route admission must reject ambiguous transformed sets.

- **ARCH-VERIFY-XFORM-EXPOSED-FIRST.** Runtime mapped values select only in the
  admitted exposed transformed set.
- **ARCH-VERIFY-XFORM-PROVENANCE.** Source correspondence comes from mapping
  derivation evidence, never reverse lookup by structural equality.
- **ARCH-VERIFY-XFORM-ADMISSION.** Mapped route sets independently satisfy
  ordinary route admission.

## 25. Attenuation confinement

For `Capability.attenuate<S,T>`, ensure hidden target has:

- required entries in `S::Closed`;
- optional entries not promised;
- public extra entries outside `S`;
- private extra entries;
- compatible rest routes outside the chosen fragment.

The generated capability must expose exactly its closed promised extension
shape plus reserved root behavior.

Dynamic/Message sends to omitted selectors must terminate at the capability
boundary rather than fall through to target dNU/dispatch.

- **ARCH-VERIFY-ATTENUATION-CLOSED.** Runtime attenuation exposes no extension
  selector outside the generated closed shape.
- **ARCH-VERIFY-ATTENUATION-DYNAMIC-CONFINED.** Dynamic and reflective paths
  cannot recover omitted hidden-target authority.

## 26. Mediation representation and escape

Instrumentation must distinguish allocations attributable to:

```text
argument Pack
Message
Invocation/Transformation
Proceed
```

A no-op nonescaping interceptor should be capable of executing without heap
allocation for these mediation products.

Then force:

- Invocation escape;
- Proceed escape;
- Message observation;
- observable identity/storage;
- guest re-entry/GC while mediation state is live.

Verify promotion/rooting and repeatable continuation semantics.

- **ARCH-VERIFY-MEDIATION-NONESCAPE.** Nonescaping mediation can remain virtual/
  stack-view based without changing observable behavior.
- **ARCH-VERIFY-MEDIATION-PROMOTE.** Escape promotes all required state before
  stack/window lifetime ends.
- **ARCH-VERIFY-MEDIATION-NO-DANGLING.** Promoted state contains no dead stack
  references and remains safe across GC/re-entry.
- **ARCH-VERIFY-PROCEED-REPEATABLE.** Optimization does not turn Proceed into a
  one-shot continuation.

## 27. Bilateral operator parity

Each registered bilateral operator needs fixtures where:

- only direct orientation exists;
- only reflected orientation exists;
- both exist with direct priority;
- RHS subtype gives reflected priority under the accepted rule;
- first orientation has no entry;
- first orientation has entry but no admitting arm;
- selected first-orientation arm calls `unsupported()`;
- selected arm raises an ordinary Error;
- runtime-only candidate result outside the enclosing operator-site R,
  producing TypeError without opposite-orientation fallback;
- runtime-only candidate result inside R, allowing typed delivery;
- generic arguments G fixed for one candidate but not transferred to fallback;
- world publication between first-candidate decline and second attempt,
  preserving the original operator frame's world;
- an independent nested send observing a newer compatible world;
- explicit direct/reflected method send is used instead of operator syntax.

For each attempted orientation, the selected arm must equal the arm ordinary
exact-selector dispatch selects for equivalent inputs.

Current accepted ordering/comparison tests must use the current reflected
selector model owned by `bilateral-operators.md` and ordering specs; retired
same-selector/reversal sketches are not an oracle.

- **ARCH-VERIFY-BILATERAL-ROUTE-PARITY.** Candidate orientation uses ordinary
  route selection unchanged.
- **ARCH-VERIFY-BILATERAL-DECLINE-ONLY.** Only the specified private decline
  outcome advances to another orientation; ordinary raised errors propagate.
- **ARCH-VERIFY-BILATERAL-NO-ARM-RETRY.** A selected arm's decline abandons the
  orientation and never chooses a less-specific arm.
- **ARCH-VERIFY-BILATERAL-EXPLICIT-SEND.** Explicit selector sends never
  reconstruct bilateral orchestration.

## 28. Artifact cross-process parity

A full portable certification must build an artifact, destroy all producer
process-local semantic/runtime identity, then load it into a fresh receiving
process/store.

Compare source-built and artifact-loaded behavior for:

- type identity/equivalence;
- generic/binder identity;
- selector identity;
- surfaces;
- route sets/arm contracts;
- exact/rest resolution;
- call-site `Sel/G/A/R`;
- conditional behavior;
- generated semantic recipes where portable;
- static bodies/call selections owned by `.telosc`;
- runtime dispatch;
- reflection descriptors.

Raw numeric `TypeId`/store/world/cache/object IDs are expected to differ.

- **ARCH-VERIFY-ARTIFACT-SEMANTIC-PARITY.** Source-built and source-free
  artifact-loaded semantic behavior is equivalent despite fresh runtime IDs.
- **ARCH-VERIFY-ARTIFACT-NO-SOURCE.** A valid source-free load cannot access
  provider source to repair/reconstruct missing authority.
- **ARCH-VERIFY-ARTIFACT-IDENTITY-RELOCATED.** Equality/parity tests compare
  stable semantic meaning rather than producer-local numeric handles.

## 29. Artifact negative and atomicity tests

Malformed artifacts must exercise:

- invalid local graph reference;
- escaped binder;
- unsupported schema/tag;
- native catalog mismatch;
- stale semantic fingerprint/proof dependency;
- mismatched callable owner/signature;
- malformed route admission product;
- invalid generated recipe reference;
- attempt to encode live Method/authority/world identity;
- excessive count/depth/resource budget.

For each failure, the receiving VM's previously current world remains valid and
no partial semantic/cache state becomes authoritative.

- **ARCH-VERIFY-ARTIFACT-FAIL-CLOSED.** Malformed/incompatible portable data is
  rejected rather than approximated or source-repaired.
- **ARCH-VERIFY-ARTIFACT-ATOMIC.** Artifact failure cannot partially publish a
  candidate behavior world.
- **ARCH-VERIFY-ARTIFACT-BOUNDED.** Untrusted counts/depths are rejected under
  deterministic decode/admission limits.

## 30. Cache semantic transparency

Run representative relation, surface, dispatch, generated-type and reflection
tests under at least these cache states:

```text
cold
warm
partially evicted
fully evicted/rebuilt
world transition
viewer transition where applicable
```

The semantic answer must be invariant.

For selected-arm caches, mutate each individual discriminating fact—receiver
exact type, world, fixed `G`, every argument type slot that influences the
verdict—and confirm the cache rejects/recomputes instead of reusing a stale
arm.

- **ARCH-VERIFY-CACHE-TRANSPARENT.** Cache presence/absence/eviction cannot
  change type, route, reflection or authority answers.
- **ARCH-VERIFY-CACHE-GUARD-COMPLETE.** Every semantic distinction influencing
  a cached verdict participates in its key/guard or is proved irrelevant.
- **ARCH-VERIFY-CACHE-NO-AUTHORITY.** Privileged/viewer-specific cache contents
  cannot act as permission.

## 31. Hot-path allocation gate

Representative hot paths must be instrumented for allocation.

At minimum, after warmup:

1. one-arm proven send;
2. cached multi-arm proven send;
3. cached multi-arm selection with one discriminating runtime argument type;
4. live Family activation;
5. no-op nonescaping proxy interception.

The first four must not require reflection/descriptor/Message/pack allocation
merely to execute dispatch. The mediation case must be architecturally capable
of zero heap allocations for Pack, Message, Invocation and Proceed when none
escapes/is observed.

These are architecture representation gates; unrelated user-method allocations
are excluded from the count.

- **ARCH-VERIFY-HOT-NO-REFLECTION-ALLOC.** Cached ordinary dispatch does not
  materialize reflection values solely to recover semantic facts.
- **ARCH-VERIFY-HOT-NO-PACK-ALLOC.** Argument discrimination may inspect frame
  slots/views without materializing an observable heap pack.
- **ARCH-VERIFY-NOOP-INTERCEPT-NO-HEAP.** Nonescaping no-op mediation can execute
  with zero heap allocation for its mediation products.

## 32. Performance equivalence gate

Optimization work is accepted only after semantic differential parity.

The implementation should retain benchmark coverage for:

- monomorphic sends;
- polymorphic/megamorphic receiver sends;
- one-arm versus multi-arm route sets;
- common numeric operator pairs, including mixed numeric routes;
- exact versus rest resolution;
- Dynamic checked boundaries;
- proxy/interception paths;
- reflection cold/warm paths where allocation regressions matter.

A performance win that changes the selected arm, world, authority result,
error/control identity or caller result boundary is a correctness failure.

- **ARCH-VERIFY-PERF-AFTER-SEMANTICS.** Performance gates run only after the
  relevant semantic differential tests pass.
- **ARCH-VERIFY-OPT-EQUIVALENT.** Direct binding, decision trees, inline caches,
  specialization and JIT/native lowering must produce the same observable
  semantic result as the conceptual kernel.

## 33. Concurrency and stress verification

If the runtime permits concurrent world publication, GC or dispatch, stress
tests must exercise:

- repeated candidate-world publication;
- sends spanning publication;
- Method/UnboundFrozenFamily retention;
- proxy/Proceed escape;
- cache eviction/rebuild;
- reflection views retaining old worlds;
- GC during native-to-guest mediation re-entry.

The test oracle remains the same immutable-world and capability-lifetime
semantics.

- **ARCH-VERIFY-CONCURRENCY-NO-TEARING.** Concurrent execution cannot observe a
  torn/partially published world.
- **ARCH-VERIFY-CONCURRENCY-LIFETIME.** Concurrent retirement/GC cannot reclaim
  semantic/world/capability backing still reachable by a valid observer.

If the runtime is currently single-threaded, these remain future concurrency
obligations rather than a requirement to introduce threading.

## 34. Required certification report

A milestone claiming typed-dispatch architecture closure must publish a report
that records, at minimum:

```text
source revision / artifact schema+ABI revisions
which architecture slices are implemented
which certification matrices ran
exact commands/gates
pass/fail counts
known skipped cases and why
allocation/benchmark evidence where required
any temporary compatibility/deoptimization strategy
all unresolved semantic/spec contradictions
```

A focused green suite cannot be generalized into closure for unrun layers.

- **ARCH-VERIFY-EVIDENCE-REVISIONED.** Certification evidence is tied to the
  exact source/spec/artifact revisions it tested.
- **ARCH-VERIFY-SKIPS-EXPLICIT.** Skipped/unimplemented gates remain visible
  gaps, not implicit passes.
- **ARCH-VERIFY-NO-INFERRED-CLOSURE.** Architectural closure is not inferred
  from unrelated unit/integration passes.

## 35. Minimum closure matrix

The following matrix is the minimum cross-layer gate for full typed-dispatch
architecture closure.

| Obligation | Static/compiler | Runtime | Reflection/capability | Artifact/fresh process |
|---|---:|---:|---:|---:|
| canonical type formation | required | required | required | required |
| subtype/membership parity | required | required | required | required |
| exact/rest resolution | required | required | required | required |
| route coverage/least arm | required | required | required | required |
| fixed generic state | required | required | required | required |
| caller Site versus selected Arm | required | required | required | required where persisted |
| one-world-per-send | n/a | required | required | required after load |
| persistent proof stability | required | required | required | required |
| authority/viewer separation | required | required | required | required |
| descriptor/capability separation | n/a | required | required | required metadata path |
| generated logical-arm identity | required | required | required | required when recipe persisted |
| root locality/final mediation | required | required | required | required executable path |
| Proceed/forward authority | required | required | required | required executable path |
| transformation provenance | required | required | required | required when compiled |
| artifact relocation/no raw IDs | n/a | n/a | n/a | required |
| cache semantic transparency | required where cached | required | required | required after materialization |
| hot-path allocation | n/a | required | mediation required | n/a |

A project may stage these gates by implementation milestone. It may not label
the entire architecture certified until every applicable cell is satisfied or
the owning feature is explicitly absent from that milestone.

### 35.1 Finding-specific adversarial regression fixtures

In addition to the cross-layer closure matrix, certification of the accepted
reflection/authority/checked-boundary amendments requires **negative** tests
for each of the following. A documentation edit, a focused positive test or
an unrun fixture cannot be reported as runtime certification.

| Fixture | Required observation | Finding |
|---|---|---|
| `RF-DESCRIPTOR-NO-CALL` | MethodTable/DynamicRoute return descriptors, including module multi-arm reflection; no Method authority can be reconstructed | D-01/D-02 |
| `RF-EXACT-FROZEN` | Acquired DynamicMethod invokes same implementation after compatible publication; live Family can see new behavior | D-01 |
| `ACQ-UNIQUE-STATIC-PACK` | UnboundFrozenFamily extraction selects unique least arm covering all static A; no runtime-sample selection | D-03 |
| `ACQ-ERROR-REDACTION` | Ambiguous/nonapplicable queries have structured errors without leaking hidden method identity | D-03 |
| `ACQ-REST-EXACT` | Acquired rest-backed Method rejects a different exact selector even when its declaration would accept that selector | D-08 |
| `AUTH-BARE-PROTOCOL-ESCAPE` | Privileged-only nominal-to-Protocol proof cannot cross to weaker public viewer through return, storage or generic substitution | D-05 |
| `AUTH-GENERATED-DELEGATE` | Legitimate Proxy<S> exposes its own authorized generated behavior, not hidden target-wide authority | D-05 |
| `BIL-SITE-R-CHECK` | Runtime-only candidate returns wrong site type: result TypeError, no fallback; compatible value succeeds | D-04 |
| `BIL-WORLD-LEASE` | W0 captured after operands persists through both candidate attempts despite W1 publication, while nested independent sends may use W1 | D-06 |
| `BIL-INDEPENDENT-G` | Declined direct candidate's G is never transferred to reflected candidate's independent generic binder | D-04 |
| `PAT-REQUIRED-WITNESS` | Optional, inaccessible, unknown-tail and unproved conditional entries do not establish required pattern existence | D-07 |
| `PAT-SYMBOLIC-REST` | Nonempty symbolic rest intersection supplies only existential matching-fragment evidence, never arbitrary call coverage | D-07 |
| `BOUNDARY-DECODE-CLASS` | Message.decode checks full pack shape without selector lookup, authority grant or persistent Call proof | D-09 |
| `BOUNDARY-EXTRACT-CLASS` | UnboundFrozenFamily.methodFor performs exact implementation authority check separate from snapshot activation | D-09 |
| `WORLD-PROOF-BEFORE-OBSERVE` | Removal/narrowing of retained proven route, conformance, result or access cannot cause a later proven typed activation failure | D-10 |
| `ART-PROOF-READMISSION` | Fresh-process artifact load revalidates proof/visibility dependencies and cannot deserialize Method authority | D-10 |

- **ARCH-VERIFY-ADVERSARIAL-BOUNDARIES.** Each applicable finding-specific
  negative test is exercised at the static, runtime, reflection/capability
  and artifact layers it affects; skipped/unimplemented cells are explicit.

## 36. Architecture closure criterion

The architecture is closed for an implementation revision only when all of the
following are true:

1. the specification closure gate passes;
2. all implemented language features use the declared canonical semantic and
   behavior kernels;
3. every checked boundary is catalogued and tested;
4. world publication preserves persistent proofs;
5. authority cannot be fabricated through reflection, caches, worlds, or bare
   structural values;
6. reflection and runtime dispatch agree without a second ontology;
7. generated mediation remains ordinary typed behavior with bounded authority;
8. artifact relocation reproduces the same semantics source-free;
9. optimization/cache/representation changes are semantically transparent;
10. required negative, lifetime and allocation gates have evidence tied to the
    tested revision.

- **ARCH-VERIFY-CLOSURE.** Typed-dispatch architecture closure is a
  cross-layer certification state, not a documentation-completion or build
  status.
