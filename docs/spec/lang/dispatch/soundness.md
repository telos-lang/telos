# Dispatch soundness obligations

Status: **authoritative for Telos NEXT**, ratified 2026-11-16; amended 2026-11-30.

This document consolidates the cross-document soundness obligations of the
dispatch suite. Individual documents define the objects and operational rules;
this document states the proof relationships that must hold when those rules
compose.

It does not introduce a second dispatch/type system. Selector identity is owned
by [selectors.md](selectors.md), surfaces by [surfaces.md](surfaces.md), route
selection by [route-sets.md](route-sets.md), call evidence by
[typed-dispatch.md](typed-dispatch.md), authority by
[authority.md](authority.md), worlds by [worlds.md](worlds.md), and mediation by
the focused capability documents.

## 1. Proven send theorem

For a proven call site:

```text
Site |= Call<S>
Arm  |= Intercepted<S>

Site::Sel      == Arm::Sel
Site::Generics == Arm::Generics

Arm::Result <: Site::Result
```

The result-subtype relationship follows from admitted static coverage plus route
result monotonicity. Runtime selection may choose a more-specific admitted arm,
but it cannot widen the caller-visible result.

Therefore a proven ordinary send or proven plain interception path requires no
outer dynamic result check merely because runtime arm selection occurred.

- **SOUND-PROVEN-SEND.** A selected arm for a proven call returns within the
  caller result contract.
- **SOUND-PROVEN-NO-ROUTE-TYPEERROR.** A fully proven call cannot newly fail its
  route/entry contract at runtime while its persistent proof remains valid.

## 2. Checked send theorem

For a checked-only site:

```text
Site |= CallSite<S>
Arm  |= Intercepted<S>

Site::Sel      == Arm::Sel
Site::Generics == Arm::Generics
```

No false theorem:

```text
Arm::Result <: Site::Result
```

is invented.

The checked boundary instead validates the value leaving the boundary against
`Site::Result`, as specified by
[checked-boundaries.md](checked-boundaries.md).

The caller `R` a checked call preserves is the one fixed at compile time
(MSG-CALLER-R-DEFAULT); the runtime never derives it.

- **SOUND-CHECKED-SEND.** Checked calls preserve caller Sel/G/A/R and validate
  the final result when no static subtype proof exists.
- **SOUND-CHECKED-NO-FORGED-PROOF.** Successful runtime selection does not
  retroactively fabricate `Call<S>` evidence.

## 3. Declared-arm and selected-arm separation

`ArmOf<S>` names one canonical instantiated declared arm contract without
claiming that a runtime kernel selected it.

`Intercepted<S>` refines `ArmOf<S>` with one event-local selection fact.

Therefore exact Method/reflection/mapping machinery may carry declared-arm
identity without fabricating interception evidence.

- **SOUND-ARM-LAYERING.** Declared-arm identity and runtime selection are
  distinct compiler-owned facts.
- **SOUND-ARM-NO-FORGE.** User code cannot construct either fact by matching
  descriptors or structurally equal callable types.

## 4. Proceed theorem

A `Proceed<S,Arm>` retains:

- exact selector;
- fixed generic arguments;
- source declared-arm argument/result contract;
- hidden original target continuation authority.

Each activation performs a **new live target send** using replacement
`Arm::Arguments`.

The new target send may select a more-specific admitted arm `B`. Route
monotonicity requires:

```text
B::Result <: Arm::Result
```

and `WORLD-PROOF-STABLE` requires the persistent source-route proof to remain
valid in any newer world observable by the continuation.

Thus the continuation may reselect without widening its retained result type.

Premise: the hidden target was statically proven to satisfy `S` at creation,
which PROXY-TARGET-NOT-DYNAMIC guarantees by rejecting `Dynamic` targets.

- **SOUND-PROCEED-RESELECT.** Live continuation reselection remains within the
  retained source-arm result contract.
- **SOUND-PROCEED-WORLD.** A newer target world cannot invalidate the retained
  typed continuation proof while remaining observable by that continuation.

## 5. Explicit forward theorem

`forward(to: target)` uses the same retained selector/G/source argument/result
contract as the mediation event, but its authority differs from Proceed.

The explicit target must be callable under authority legitimate for that target
at the forwarding site or authority carried by the target capability itself.

The hidden original target's creator authority is not transferable to the
explicit target.

- **SOUND-FORWARD-NO-DEPUTY.** Explicit redirect cannot apply creator-private
  hidden-target authority to an arbitrary third-party target.
- **SOUND-FORWARD-TYPED.** Once authority and callability are proven, ordinary
  route monotonicity/result rules make the redirected typed send sound.

## 6. Transformation theorem

For a source declared arm:

```text
A |= ArmOf<S>
A.Arguments = P
A.Result    = R
```

uniform mapping forms one exposed arm:

```text
E |= MappedArmOf<S,FA,FR>
E.Source    = A
E.Arguments = MapPack<P,FA>
E.Result    = FR<R>
```

The admitted transformed route kernel selects `E` against the mapped caller
arguments. It does **not** preselect `A` using those mapped values.

For a proven exposed site:

```text
Site |= Call<TransformedSurface<S,FA,FR>>
E    |= Intercepted<TransformedSurface<S,FA,FR>>

E::Result <: Site::Result
```

The transformer receives exactly `E::Arguments`. Proceed accepts exactly
`E::Source::Arguments`. The transformer returns exactly `E::Result`.

- **SOUND-XFORM-EXPOSED-SELECT.** Selection occurs in the exposed mapped route
  set.
- **SOUND-XFORM-SOURCE-PROVENANCE.** Source correspondence comes only from the
  canonical mapping derivation; no reverse structural search/Rekey is used.
- **SOUND-XFORM-RESULT.** Proven transformed callers receive a result within
  their admitted transformed route result.
- **SOUND-XFORM-CHECKED.** Checked transformed callers retain the outer
  Site::Result boundary check.
- **SOUND-XFORM-ADMITTED-PREMISE.** The theorem's premise that the exposed
  route set is admitted is established by ground computation or by the
  XFORM-ADMISSION-PREMISE/XFORM-ADMISSION-TRIVIAL rules of
  [transformers.md](transformers.md); it is never assumed for a symbolic
  transformed surface. TRIVIAL applies only under the variance computed by
  TMAP-VARIANCE.
- **SOUND-XFORM-IDENTITY-ARGUMENTS.** Under an identity argument map, handler
  code may pass `arguments` to `proceed(with:)` because TMAP-IDENTITY
  normalizes `MapPack<Source::Arguments, FA>` to `Source::Arguments` even when
  the source pack is symbolic.

## 7. LowerArguments theorem

`LowerArguments<FA>.lower<T>(FA<T>) -> T` is slotwise and parametric in the
original slot type.

`Transformation.lowered(using:)` owns pack traversal and reconstructs the
source complete pack while preserving labels/order/rest-lane structure.

The mapper itself receives no selector, label, position, Site or Arm metadata.

Therefore lowering cannot silently alter call shape or select a different
operation.

- **SOUND-XFORM-LOWER-SHAPE.** Generic lowering changes values/types slotwise,
  not selector or pack topology.
- **SOUND-XFORM-LOWER-NO-DYNAMIC.** Lowering requires no erased Dynamic pack.

## 8. Attenuation theorem

For attenuation by promised protocol `S`, the generated capability exposes:

```text
reserved root base
+
required routable extension entries of S::Closed
```

and no other extension stubs.

An omitted selector therefore has no path to the hidden target:

- ordinary typed send cannot prove it from the closed surface;
- Dynamic/Message send reaches a miss on the capability object;
- reflection cannot synthesize a missing executable stub;
- final target methods do not bypass the absence.

Premises: the target is statically typed (PROXY-TARGET-NOT-DYNAMIC);
ordinary subtyping proves `T::Surface <: S::Requirements::Open` under the
creator's viewer (CAP-COVERAGE); certified generated shape is a subtype of
`S::Closed` (CAP-RESULT-SOUND); and no language operation recovers the target
or a wider view (CAP-NO-RECOVER). An omitted selector here is outside all
certified required routable domains, including retained symbolic rest domains.

The analogous restriction property for a bound live Family follows from
FAM-RESTRICT-COVERAGE, FAM-RESTRICT-CLOSED and FAM-RESTRICT-AUTHORITY:
the restricted family activates only certified routes inside its original
acquired scope, even after erasure or reification. The proof is not a
nominal receiver-to-protocol proof and cannot recover additional authority.

- **SOUND-ATTENUATION-CLOSED.** Capability shape enforces the closed authority
  boundary.
- **SOUND-ATTENUATION-NO-HIDDEN-REACH.** Missing extension selectors cannot reach
  hidden target behavior through dispatch or reflection.

## 9. Contract and authority theorem

Structural contracts/descriptors and executable authority are separate.

Observation of:

- Protocol/SurfaceDescriptor;
- MethodDescriptor/MethodTable;
- Call/Arm descriptors;
- TypeDescriptor;

never grants non-public execution authority.

Authority-bearing capabilities arise only through authorized acquisition or
explicit capability construction. Their provenance is immutable and their
authority domain cannot widen through binding, wrapping, passing, reflection or
world publication.

- **SOUND-AUTH-NO-EXPAND.** Authority after an ordinary capability operation is
  a subset of the authority legitimately acquired before it, except for a new
  explicit authorized acquisition.
- **SOUND-DESCRIPTOR-NO-EXECUTION.** Descriptor possession cannot be converted
  into executable implementation authority without the checked acquisition
  boundary.

## 10. Method reflection/acquisition theorem

Root:

```telos
methodFor(_ selector: Selector) -> Option<MethodDescriptor>
```

is observational. Selector-only lookup returns `None` when a multi-arm route
cannot be reduced to one logical arm.

`MethodTable` and `DynamicRoute` may resolve a descriptor using fixed/inferred
G plus argument descriptors.

`UnboundFrozenFamily.methodFor<A,Sel>` is distinct: it uses a frozen snapshot and
argument-pack evidence to identify one arm, then performs implementation
authority acquisition and returns `DynamicMethod`.

`DynamicMethod.typed<H,Sel,F>()` is the checked narrowing to invariant typed
`Method` (MTH-DYNAMIC-TYPED-EXACT, MTH-DYNAMIC-TYPED-RECEIVER).

- **SOUND-METHODFOR-OBSERVATIONAL.** Root methodFor cannot smuggle executable
  authority through a selector query.
- **SOUND-METHOD-ACQUIRE-STAGED.** Descriptor resolution, exact implementation
  acquisition and typed exact narrowing are separate stages.

## 11. World compatibility theorem

Let a typed capability/code object retain persistent proof `Q` established in
world `W0`.

If a live activation may observe newer world `W1`, publication compatibility
requires:

```text
Q valid in W0
W1 observable by dependent typed capability
--------------------------------------------
Q remains semantically valid for that capability in W1
```

An implementation may reject publication, version-split, deopt/rebuild,
recompile/restart, or retain an older compatible lineage. It may not simply
publish and allow a previously proven typed activation to degrade into a new
miss, route TypeError, incompatible result or AccessError.

Premise: every persistent proof dependency is registered when established
(WORLD-PROOF-REGISTERED), so publication validation sees all of them,
including on behavior removal.

- **SOUND-WORLD-PERSISTENT-PROOF.** WORLD-PROOF-STABLE preserves every
  persistent proof needed by live typed capability contracts.
- **SOUND-WORLD-NO-SILENT-DEGRADE.** World publication cannot silently convert a
  proven operation into a checked/failing one.

## 12. Runtime understands theorem

`x understands rhs` is compiler-owned and therefore cannot be forged by user
method override.

Runtime truth is world-relative. Flow evidence produced by the predicate is
valid only under the world that established it or an equivalent compatibility
certificate.

If the relevant world changes, the implementation revalidates or deoptimizes
before consuming the evidence.

- **SOUND-UNDERSTANDS-SEALED.** Flow refinement derives only from compiler-owned
  surface-resolution semantics.
- **SOUND-UNDERSTANDS-WORLD.** Runtime refinement cannot consume stale
  world-sensitive evidence.

## 13. Additional closure theorems

### Bilateral site result safety

For a statically admitted bilateral expression with established result `Rsite`,
every successful normal return satisfies `Rsite`. Ordinary route admission
proves the required subtype relationship for statically covered candidates;
a runtime-only candidate with no such proof crosses
`BOUNDARY-BILATERAL-SITE-RESULT` before typed delivery. An incompatible
returned value is an ordinary result `TypeError`, never a fallback signal.
Each orientation's fixed generic arguments are independent and preserved
within that exact-selector candidate operation. Both candidates share one
operator-frame world, although nested sends may be live.

- **SOUND-BILATERAL-SITE-RESULT.** Every normally returned bilateral result
  inhabits the established site result under static subtype proof or an
  explicit checked membership boundary; failure never backtracks.
- **SOUND-BILATERAL-WORLD.** Bilateral fallback cannot splice candidate
  entries/selection from two different worlds.

### Cross-view bare structural exports

Suppose a nominal-to-Protocol proof is established under privileged viewer
`V`, and a bare value is exported under weaker destination visibility `U`.
The exported Protocol promise is sound only when the required surface
relationship is independently valid under `U`. A legitimately acquired
identity-bearing proxy/callable capability may instead realize the promised
surface using its **own** authorized behavior without making its hidden
underlying target publicly callable. Generic substitution, public return,
storage or closure capture cannot transform a local viewer proof into an
unqualified transferable witness.

- **SOUND-BARE-EXPORT.** Bare structural exports cannot smuggle non-public
  invocation authority through privileged-only subtype evidence.

### Exact Method selector scope and pattern evidence

An acquired exact Method is invokable only for its captured exact selector and
a declaration route accepting that selector. A symbolic rest declaration
that accepts more selectors does not enlarge the Method's authority.
UnboundFrozenFamily extraction must identify one unique least covering declared
arm for its complete static pack, and separately authorize exact extraction.

`UnderstandsPattern<P>` proves existence of one required matching effective
selector (including valid symbolic-rest witnesses) in its viewer/world. It
does not prove `Applies<Sel,G,A>` for arbitrary `Sel` matching the pattern.

- **SOUND-METHOD-EXACT-SCOPE.** Exact Method invocation cannot widen its
  captured selector or implementation authority through rest compatibility.
- **SOUND-UNDERSTANDS-EXISTENTIAL.** Selector-pattern evidence cannot be
  promoted into arbitrary-selector applicability/coverage.

## 14. Generated proxy identity theorem

Generated runtime type identity is derived from semantic synthesis recipe:
mode, normalized exposed/source surface, canonical type-map recipes where
applicable, symbolic rest topology and semantic stub ABI/version.

Per-instance target/handler identity, authority provenance and process-local
world identity are excluded.

Therefore two instances may share generated type identity without sharing
authority or hidden target state.

- **SOUND-GENERATED-TYPE-NO-AUTHORITY.** Sharing a generated class/type cannot
  merge or transfer per-instance authority.
- **SOUND-GENERATED-XFORM-PROVENANCE.** Transforming generated type synthesis
  retains enough source/map recipe identity to preserve continuation
  correspondence even when exposed rows are structurally equal.

## 15. Representation theorem

Invocation/Proceed/Transformation may be stack views, virtual objects or
heap-promoted GC-traced objects.

Optimization is sound only if:

- already-evaluated arguments remain alive while viewed;
- escaping state is promoted before stack lifetime ends;
- Proceed remains repeatable;
- Message laziness preserves observable semantics;
- guest re-entry cannot expose unrooted runtime-native state;
- no promoted object retains dead stack references.

- **SOUND-REPRESENTATION-ERASURE.** Allocation strategy does not alter typed
  capability semantics.
- **SOUND-REPRESENTATION-ESCAPE.** Escape promotion preserves lifetime and
  identity without dangling frame references.

## 16. Global closure obligations

Every dispatch implementation must preserve all of the following simultaneously:

1. exact selector identity contains no parameter types;
2. one exact selector has one effective admitted route set;
3. least-applicable-arm runtime selection;
4. result monotonicity toward more-specific arms;
5. one fixed G before arm selection;
6. CallSite is not Call proof;
7. caller A/R remain distinct from selected-arm declared A/R;
8. finality does not bypass mediation;
9. const is metadata, not a surface/route obligation;
10. no Rekey/reverse arm search;
11. descriptors do not grant execution authority;
12. generated root operations remain local;
13. proxy/capability hidden state cannot be unwrapped by ordinary reflection;
14. live typed capabilities observe only proof-compatible worlds;
15. every erased-to-typed transition is present in the closed checked-boundary
    catalogue.

## Invariants

| ID | Statement |
|---|---|
| SOUND-PROVEN-SEND | selected proven arms return within caller result |
| SOUND-CHECKED-SEND | checked caller contracts are preserved and validated |
| SOUND-ARM-LAYERING | declared and selected arm evidence remain distinct |
| SOUND-PROCEED-RESELECT | continuation reselection preserves result bound |
| SOUND-FORWARD-NO-DEPUTY | explicit redirects cannot borrow hidden-target authority |
| SOUND-XFORM-EXPOSED-SELECT | transformations select mapped exposed arms |
| SOUND-XFORM-SOURCE-PROVENANCE | mapped source identity comes from derivation evidence |
| SOUND-ATTENUATION-CLOSED | closed generated shape confines attenuation |
| SOUND-AUTH-NO-EXPAND | ordinary capability operations never widen authority |
| SOUND-DESCRIPTOR-NO-EXECUTION | metadata never directly becomes executable authority |
| SOUND-METHOD-ACQUIRE-STAGED | observation/acquisition/typed narrowing are separate |
| SOUND-WORLD-PERSISTENT-PROOF | live worlds preserve persistent typed proofs |
| SOUND-UNDERSTANDS-WORLD | runtime understands evidence is world-guarded |
| SOUND-GENERATED-TYPE-NO-AUTHORITY | generated type sharing never shares authority |
| SOUND-REPRESENTATION-ESCAPE | representation optimizations preserve safe lifetimes |
