# Route sets

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

A route set is the admitted overload set for one exact operation selector in one
receiver/world context. A route arm is a callable implementation contract. An
arm is never a selector, and selector identity never contains parameter types.

This document owns route-set formation, inheritance, generic instantiation,
static coverage, runtime least-arm selection, route-set subtyping and the
world/reflection rules required to keep those views coherent.

## 1. Entry and arm model

For one exact selector `Sel`, an effective entry contains one or more arms.

An arm consists of:

```text
generic binder G
argument pack P
result type R
implementation/declaration identity
per-arm metadata such as const, holder and attributes
```

The callable contract of one monomorphic arm is:

```text
P -> R
```

A route set of two or more arms is the intersection-like callable object whose
runtime behavior is least-applicable-arm selection.

- **ROUTE-CONCEPTUAL.** An arm is never a selector.
- **ROUTE-ENTRY.** One exact selector has one effective entry and one admitted
  effective route set.
- **ROUTE-SINGLE-UNCHANGED.** A one-arm selector behaves as an ordinary callable
  and needs no route head or selection decision tree.
- **ROUTE-ARM-CODE.** Executable bodies belong to arms. The route-set head is
  compiler/VM dispatch machinery, not an independently authored body.
- **ROUTE-HEAD-HIDDEN.** A synthesized route-set head has no `Method` identity,
  declaration origin, callable-reference identity or independent reflection
  entry. Reflection exposes the admitted arms and route-set descriptor.
- **ROUTE-NO-RESULT-SELECT.** Results and contextual expected types never choose
  an arm.
- **ROUTE-NO-CONVERSION.** Implicit conversions never participate in arm
  selection.
- **ROUTE-ARGUMENT-ORDER.** Call arguments are evaluated exactly once, left to
  right, before runtime route selection.
- **ROUTE-CONST-METADATA.** `const` is per-arm implementation and
  static-evaluation metadata. It is not part of the callable route contract and
  therefore does not participate in route equality, specificity, coverage,
  monotonicity, route-set subtyping or arm selection.
- **ROUTE-CONST-SEPARATE-PROOF.** A static-evaluation site that requires const
  execution must separately prove const eligibility of the implementation path
  it will execute. Proxy, forwarding and mapped generated arms do not inherit a
  behavioral const promise merely because a corresponding source arm is const.

## 2. Eligible declarations

Several declarations with one exact selector in one declaration body form arms
with no marker.

```telos
class Formatter {
  format(_ value: Int) -> String { ... }
  format(_ value: Float) -> String { ... }
  format(_ value: Number) -> String { ... }
}
```

There is no `overload` keyword.

- **ROUTE-SAME-BODY.** Same-body declarations with the same exact selector are
  route arms.
- **ROUTE-NO-OVERLOAD-MARKER.** Arm formation is determined entirely by
  semantic domain relations. No source marker records author intent.
- **ROUTE-KINDS.** Multi-arm route sets are permitted for instance and
  class-side Methods, subscript get/set, explicit setters, module functions
  within one module, and protocol/trait requirements or implementations that
  contribute behavior.
- **ROUTE-ZERO-SLOT.** Zero-argument getters and other zero-slot selectors have
  one arm.
- **ROUTE-REST-FIXED.** Open rest lanes do not discriminate arms. Arms in one
  rest-capable set have compatible rest topology and equal rest-lane element
  contracts.
- **ROUTE-NO-DEFAULTS.** Multi-arm parameters do not use defaults to create
  alternate dispatch domains.
- **ROUTE-LABELS-FIRST.** Different labels create different selectors before
  route-set formation.
- **ROUTE-ACCESS-UNIFORM.** Access/export visibility belongs to the effective
  selector entry, not to individual arms. One route set cannot expose only a
  selected subset of its arms to the same viewer.

Tooling may warn when a declaration unexpectedly coexists with inherited arms.
Such a warning is a lint and cannot affect semantics.

## 3. Specificity

For instantiated arm packs `P` and `Q` of the same selector shape:

```text
P more-specific-than Q  iff  P <: Q
```

Argument-tuple subtyping is pointwise covariant over argument slots. Labels and shape
already agree because the selector is fixed.

- **ROUTE-SPECIFIC.** Route specificity is argument-pack subtyping.
- **ROUTE-EQUIVALENT-DOMAIN.** Two arms with equivalent instantiated domains in
  the same effective set are duplicate declarations and are rejected.
- **ROUTE-DISJOINT.** Arms whose domains have empty intersection are unordered
  but coherent without a meet arm.
- **ROUTE-APPLIED-MEET.** Overlap of applied types follows the declared variance
  and the ordinary type relation.

## 4. Coherence: one least admitting arm

For every runtime argument tuple admitted by an effective route set, there
must be one unique least admitting arm.

Two arms are coherent when they are ordered by specificity, disjoint, or
unordered but covered by an explicit meet arm.

For unordered overlapping arms `A` and `B`, the meet arm must admit the
pointwise semantic meet of their domains and be at least as specific as both.

```telos
f(_ x: Expr, _ y: Stmt) -> Node { ... }
f(_ x: Stmt, _ y: Expr) -> Node { ... }
f(_ x: Expr & Stmt, _ y: Expr & Stmt) -> SpecialNode { ... }
```

- **ROUTE-UNAMBIGUOUS.** Every admitted runtime argument tuple has one unique
  least admitting arm.
- **ROUTE-MEET.** Unordered overlapping domains require an explicit admitted
  meet arm.
- **ROUTE-MEET-EXPLICIT.** The compiler does not synthesize user bodies for
  meets.
- **ROUTE-TESTABLE.** Runtime-discriminating types in a multi-arm set must have
  complete runtime membership tests.
- **ROUTE-NO-USER-CODE.** Selection runs only certified membership tests and
  route metadata.

## 5. Result monotonicity

If arm `A` is more specific than arm `B`, then:

```text
A.Result <: B.Result
```

This is required at admission.

```telos
render(_ x: Shape) -> Image
render(_ x: Circle) -> CircleImage
```

where `CircleImage <: Image`.

- **ROUTE-MONOTONE.** More-specific arms return subtypes of less-specific arms.
- **ROUTE-MONOTONE-TRANSITIVE.** Any runtime specialization below a statically
  covered arm remains within the caller-visible result bound.
- **ROUTE-RESULT-NO-INFERENCE.** An expected result type may reject a completed
  call but never changes inference, coverage or arm selection.

ROUTE-MONOTONE is the theorem used by typed sends, family activation,
`proceed`, `forward` and proxy mediation.

## 6. Generic route sets

All arms of one generic route set use one generic phase. After alpha-renaming,
every arm has the same generic arity, equivalent bounds and compatible binder
modes.

One call fixes one `G` before arm selection:

```text
entry lookup
  -> fix/infer G
  -> substitute G into every arm
  -> select the least admitting instantiated arm
```

- **ROUTE-GENERIC-UNIFORM.** Generic arity/bounds are uniform across one set.
- **ROUTE-EQUAL-BOUNDS.** Comparable generic callable contracts require
  equivalent bounds after alpha-renaming.
- **ROUTE-INSTANTIATE-FIRST.** `G` is fixed before arm selection.
- **ROUTE-NO-G-SELECT.** Generic arguments never discriminate arms.
- **ROUTE-G-NO-RESULT-INFER.** Expected result types never infer `G`.
- **ROUTE-RIGID.** Formation/coherence holds for every admitted instantiation.
- **ROUTE-G-PRESERVED.** After a call has fixed `G`, adjacent dispatch
  capabilities preserve it exactly.

## 7. Runtime selection

For one receiver, exact selector, fixed `G`, argument values and dispatch
world:

1. resolve the receiver's effective route set;
2. substitute fixed `G`;
3. test only discriminating runtime argument slots;
4. collect admitting arms;
5. select the unique least arm under ROUTE-SPECIFIC;
6. invoke that arm.

- **ROUTE-RUNTIME-SELECT.** Runtime dispatch chooses the least admitting arm.
- **ROUTE-RECEIVER-FIRST.** Exact receiver specialization and captured world
  determine the effective set before argument types choose an arm.
- **ROUTE-MISS-TYPEERROR.** If the selector resolves but no arm admits the
  values, the call raises `TypeError`; it does not become dNU.
- **ROUTE-NO-FALLTHROUGH.** Once an arm is selected, dispatch does not try a
  less-specific arm merely because the body raises or declines.
- **ROUTE-OPT-NOT-SEMANTICS.** Decision trees, caches and direct bindings choose
  the same arm as the conceptual least-arm algorithm.

## 8. Static coverage

A static send to a multi-arm entry is admitted only if the route set covers the
static argument pack.

For union members and sealed-sum alternatives, typing splits the argument pack
into semantic atoms, taking the Cartesian product across slots, subject to the
bounded split limit. Each atom needs a covering arm whose pack is a supertype.

- **ROUTE-COVER.** Every static argument atom has a covering arm.
- **ROUTE-RESULT.** The static result is the normalized union of the results of
  the least covering arms for those atoms.
- **ROUTE-SPLIT-LIMIT.** One static call materializes at most 64 argument atoms.
  An equivalent symbolic coverage proof is permitted.
- **ROUTE-INFER-SYNTH.** Multi-arm arguments synthesize their own types unless
  every arm agrees on one slot type, which may then be used as an expected
  type. There is no per-arm backtracking.
- **ROUTE-STATIC-RUNTIME.** Every runtime arm selected beneath a statically
  covered atom returns a subtype of ROUTE-RESULT.

A selecting proven send therefore cannot fail merely because the runtime value
chooses a more-specific arm.

## 9. Dynamic arguments and checked sends

`Dynamic` is not proof of a route domain. It creates a checked boundary.

For a Dynamic slot, every arm is initially a candidate. Runtime selection
performs the entry check; no admitting arm is `TypeError`. After activation,
the caller's expected result is checked as specified by
[typed-dispatch.md](typed-dispatch.md).

- **ROUTE-DYNAMIC-ARGUMENT.** Dynamic slots are checked by runtime selection.
- **ROUTE-DYNAMIC-G.** If an operation carries fixed `G`, use it; otherwise
  invoke the shared Dynamic generic-inference kernel once before selection.
- **ROUTE-DYNAMIC-SAME-KERNEL.** Dynamic sends, `Message#send(to:)`, dynamic
  family activation and reflective Dynamic resolution share generic inference
  and least-arm selection.

## 10. Inheritance

A subclass effective set starts from the superclass effective set.

For a declared local arm with domain `P`:

```text
Shadow(P) = { inherited Q | Q <: P }
```

The local arm replaces every arm in `Shadow(P)`. For each replaced
`Q -> Rq`, the local result `Rp` must satisfy `Rp <: Rq`.

Inherited arms outside `Shadow(P)` survive. The complete resulting set is
rechecked for coherence, monotonicity, generic uniformity and runtime
testability.

```telos
class Base {
  f(_ x: Circle) -> Shape { ... }
}

class Wider is Base {
  f(_ x: Shape) -> Circle { ... }
}

class Specific is Base {
  f(_ x: Disc) -> Circle { ... }
}

class PairBase {
  f(_ x: Circle) -> Shape { ... }
  f(_ x: Text) -> Shape { ... }
}

class Mixed is PairBase {
  f(_ x: Shape) -> Circle { ... }
}
```

- **ROUTE-SHADOW.** A wider/equal local arm shadows inherited domains below it.
- **ROUTE-SHADOW-RESOLVED.** Shadowed arms leave the effective set before the
  rest is rechecked.
- **ROUTE-OVERRIDE-SUB.** The admitted subclass set preserves the inherited
  caller contract.
- **ROUTE-SUPER.** `super` selects against the superclass effective set in
  the captured world.
The earlier `ROUTE-NO-OVERLOAD-MARKER` rule also applies to inherited
coexistence; it is not a second normative rule definition.

## 11. Finality

`final` is an inheritance/conformance replacement constraint.

A final selector admits no later behavioral replacement or extension of its
effective route set. All arms of one effective set are uniformly final or
non-final.

- **ROUTE-FINAL-UNIFORM.** Finality applies to the whole effective selector set.
- **ROUTE-FINAL-INHERITANCE-ONLY.** Finality restricts later behavioral
  replacement. It does not make the selector non-routable, does not exclude it
  from uniform transformations, and does not bypass interception.
- **ROUTE-FINAL-DIRECT-BIND.** Direct binding is permitted only when receiver
  representation proves the nominal final implementation is the receiver.
  Structural/proxy receiver typing is not that proof.
- **ROUTE-FINAL-REFLECT.** Reflection may expose finality as metadata.

## 12. Trait/impl arms and global coherence

Applicable impl behavior contributes ordinary arms to the effective set.

- **ROUTE-IMPL-ARMS.** Applicable impl members contribute route arms.
- **ROUTE-ORPHAN.** Adding an arm follows the language ownership/orphan rule.
- **ROUTE-COHERENT.** One exact arm domain cannot acquire two competing
  declarations in one effective receiver/world context.
- **ROUTE-LINK-CHECK.** A candidate linked world rechecks merged route sets
  before publication.
- **ROUTE-GLOBAL-ARMS.** Applicable linked impl arms in the captured world are
  runtime candidates even when the sending module could not name the impl.
  Visibility narrows static proof/acquisition; it does not rewrite coherence.
- **ROUTE-MODULE-OWNED.** Module-function route sets never merge across modules
  merely because their source names match.

## 13. Conditional behavior

Conditional behavior is present only when its certified guard holds for the
exact receiver application.

- **COND-ENTRY.** Conditional arms retain guard + target.
- **COND-DYNAMIC.** Runtime lookup evaluates the guard at the exact receiver
  type; false means absent.
- **COND-PROVEN.** Static proof guarantees a compatible effective contract for
  every runtime receiver admitted by that proof.
- **COND-RESPONDS.** Selector queries, family acquisition and reflection honor
  the same guard semantics.
- **COND-MEMO.** Guard-sensitive caches include world, exact receiver and
  generic facts required by the guard.

## 14. Route-set subtyping

An admitted route set `P` is a subtype of `Q` when every call domain
promised by `Q` is covered by `P` and `P`'s caller-visible result on that
domain is a subtype of `Q`'s result.

The relation is semantic rather than arm-count equality.

- **ROUTE-SUB.** Route-set subtyping is call-domain coverage plus covariant
  results.
- **ROUTE-TAIL.** A subtype may have additional more-specific arms when
  ROUTE-SUB holds.
- **ROUTE-PROTOCOL-EQ.** Semantically equivalent admitted route contracts are
  one protocol callable contract even when implementation arms differ.
- **ROUTE-ROOT-STABLE.** Reserved root selector specializations remain legal
  only when the effective route contract is semantically equivalent to the
  universal root contract.

## 15. Type-level coverage

```telos
intrinsic trait Applies<
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> {
  type Route |= CallShape
}

type RouteFor<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> = <S as Applies<Sel, G, A>>::Route

type ResultFor<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> = RouteFor<S, Sel, G, A>::Result
```

For one-arm entries, `Accepts<Sel,G>` supplies the direct instantiated
callable route.

- **ROUTE-ACCEPTS.** `Accepts` has a single `CallShape` projection only for
  one-arm instantiated entries.
- **ROUTE-APPLIES.** `Applies` is the compiler-derived proof of coverage for
  one static pack.
- **ROUTE-NO-USER-EVIDENCE.** User code cannot forge route-coverage evidence.

Call-site key forms are specified in [typed-dispatch.md](typed-dispatch.md).

## 16. Methods and families

Typed callable capabilities consume route sets as follows:

- `Method`: one captured arm;
- `BoundMethod`: one captured arm + receiver;
- live `Family`: ordinary live send/selection;
- `AssociatedFamily`: associated live selection over its retained associated fragment;
- `UnboundFrozenFamily`: frozen snapshot of effective arms;
- `FrozenFamily`: selection among that frozen snapshot;
- `DynamicMethod`: one checked exact arm handle.

- **ROUTE-METHOD-ARM.** A Method always denotes one implementation arm.
- **ROUTE-FAM-SEND.** Live family activation is ordinary send semantics.
- **ROUTE-AFAM-SELECT.** AssociatedFamily activation uses the same admitted
  route-set coverage, generic fixing and least-arm selection kernel without
  synthesizing an instance receiver.
- **ROUTE-SNAPSHOT.** Snapshot activation selects only among captured arms.
- **ROUTE-INVOKE.** Exact Method/DynamicMethod invocation does not select
  another arm.

[typed-callables.md](typed-callables.md) owns Method/Family/frozen capability types; [associated-family.md](associated-family.md) owns AssociatedFamily.

## 17. Proxies, transformation and forwarding

A generated proxy has one physical entry trampoline per required routable exact
entry of its promised surface and one symbolic trampoline per required routable
rest declaration. One physical exact trampoline represents the whole route set
for its selector.

The trampoline is not itself a Method. Semantically, the generated proxy also
has one **logical generated arm** for every arm of the exposed route set. Those
logical arms carry callable contracts, generated implementation identity and
reflection identity even when several of them share one machine-code
trampoline.

For an ordinary proxy activation:

1. preserve/fix exact selector and `G`;
2. run the promised/exposed route kernel and select its logical arm;
3. construct compiler-owned selected-arm evidence for that arm contract;
4. invoke interception.

For a transforming proxy activation:

1. preserve/fix exact selector and `G`;
2. run the **mapped exposed** route kernel against the caller's mapped
   arguments;
3. retain the mapping derivation's intrinsic correspondence from that selected
   exposed arm to its source declared arm;
4. construct selected exposed-arm evidence plus declared source-arm evidence;
5. invoke transformation.

The transforming path never attempts to select a source arm using mapped caller
arguments.

- **ROUTE-STUB-ENTRY.** One physical generated trampoline represents one
  routable surface entry, not one machine-code stub per arm.
- **ROUTE-STUB-LOGICAL-ARMS.** Every exposed route arm has one logical generated
  arm even when several logical arms share one physical trampoline. Method and
  reflection identity attach to logical arms, never to the trampoline/head.
- **ROUTE-STUB-REST.** A rest trampoline preserves the incoming exact selector
  and symbolic declaration provenance; each resolved exact call still has the
  corresponding logical generated-arm contract.
- **ROUTE-ARM-EVIDENCE.** Declared-arm and selected-arm evidence carry the exact
  instantiated declared arm pack/result and cannot be constructed by user code.
- **ROUTE-XFORM-EXPOSED-SELECT.** Transforming proxies select an exposed mapped
  arm first. They do not perform source-route selection on mapped arguments.
- **ROUTE-MAP-PROVENANCE.** Uniform surface mapping retains canonical
  source-to-mapped arm correspondence as compiler-owned derivation evidence.
  Correspondence is never recovered by searching an unrelated or merely
  structurally equal row.
- **ROUTE-TARGET-RESELECTS.** `proceed` and `forward` are ordinary live
  target sends and may choose a more-specific target arm; ROUTE-MONOTONE keeps
  the retained source-arm result bound sound.
- **ROUTE-MAP.** Uniform surface maps rebuild each routable non-reserved arm;
  the rebuilt set passes ordinary admission.
- **ROUTE-FINAL-NO-BYPASS.** Final arms are mediated like every other
  non-reserved route.

Compile-time `forward T to member` emits proven-send stubs for required
routable entries not directly declared by the forwarding class.

## 18. World semantics

Dispatch-world lifetime and publication compatibility are normative in
[worlds.md](worlds.md).

Route selection for one send uses one captured immutable world. Live families,
proxies and continuations may observe later worlds on later sends, while exact
Method handles and snapshot MethodFamilies retain their acquired implementation
state.

Most importantly, publication is constrained by `WORLD-PROOF-STABLE`: a newer
world observable by already-loaded typed code or an existing typed capability
must preserve the persistent route/surface/conformance proofs on which that
code/capability depends. Direct-binding compatibility is only one instance of
that broader rule.

The owning world invariants are WORLD-ONE-SEND, WORLD-STATIC-COMPAT and
WORLD-PROOF-STABLE in [worlds.md](worlds.md). Route-set publication must in
particular preserve persistent route coverage, result-monotonicity and
required-entry proofs for dependent typed capabilities.


## 19. Reflection

Reflection uses the same generic-inference and route-selection kernels.

```telos
intrinsic data RouteDescriptor(
  signature: CallableSignature,
  origin: Option<BehaviorOrigin>,
)

intrinsic data RouteSetDescriptor(
  arms: PositionalPack<RouteDescriptor>,
)

primitive class DynamicRoute {
  native selector -> Selector
  native descriptor -> RouteSetDescriptor
  native methods -> PositionalPack<MethodDescriptor>

  native resolve(
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodSelectionDescriptor>

  native resolveDynamic(
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodResolution>
}
```

- **ROUTE-CANONICAL.** Reflected arms use a canonical most-specific-first
  linear extension, with semantic descriptor fingerprint tie-breaking.
- **ROUTE-REFLECT-FIXED-G.** Fixed-G reflection substitutes exactly supplied
  `G` before argument tests. Reflection uses ordinary
  `PositionalPack<TypeDescriptor>` values for supplied type/argument
  descriptors; no separate undefined view type participates in semantics.
- **ROUTE-REFLECT-DYNAMIC.** Dynamic reflection invokes the shared Dynamic-G
  kernel and then fixed-G selection.
- **ROUTE-REFLECT-SAME-KERNEL.** Reflection has no independent overload
  resolution algorithm.
- **ROUTE-REFLECT-DESCRIPTIVE.** DynamicRoute reflection returns
  MethodDescriptor/selection data. It does not acquire executable
  DynamicMethod authority.
- **ROUTE-DESC-ADMITTED.** Reflected executable sets are already admitted.

## 20. Diagnostics

For an existing selector with no admitting runtime arm, diagnostics retain the
first slot where the viable frontier becomes empty.

- **ROUTE-DIAG-FIRST-SLOT.** Report the first slot eliminating all candidates.
- **ROUTE-DIAG-EXPECTED-UNION.** Expected is the normalized union of parameter
  types from candidates viable before the failing test.
- **ROUTE-DIAG-SUBSTITUTED.** Expected types include receiver/generic
  substitution.
- **ROUTE-DIAG-ASSIGNED.** Setter assigned-value failure is reported as the
  assigned value, not as an ordinary selector slot.
- **ROUTE-DIAG-BOUNDED.** Candidate presentation is deterministic and bounded.

## 21. Semantic limits

Route admission is deterministic and bounded.

| Dimension | Limit |
|---|---:|
| semantic relation/admission steps | 10,000 |
| distinct relation pairs per constituent subtype query | 1,000 |
| recursive fixed-point iterations per relation round | 100 |
| reified type depth | 128 |
| arms in one effective route set | 256 |
| materialized static call atoms | 64 |

- **ROUTE-ADMISSION-LIMIT.** Exhausting an admission budget rejects the
  candidate with a deterministic complexity diagnostic.
- **ROUTE-BUDGET-NO-GUESS.** Budget exhaustion is neither subtype success nor
  subtype failure.
- **ROUTE-LINK-BOUNDED.** Link/load candidate worlds obey the same limits.
- **ROUTE-RUNTIME-ADMITTED.** Runtime selection sees only admitted route sets.

## Invariants

| ID | Statement |
|---|---|
| ROUTE-CONCEPTUAL | arms are not selectors |
| ROUTE-CONST-METADATA | const is arm metadata, not route-contract structure |
| ROUTE-SAME-BODY | same-selector declarations form arms without a marker |
| ROUTE-HEAD-HIDDEN | synthesized route heads have no Method/reflection identity |
| ROUTE-NO-OVERLOAD-MARKER | no overload keyword participates in semantics |
| ROUTE-ACCESS-UNIFORM | access/export status is uniform across an effective selector route set |
| ROUTE-SPECIFIC | domain pack subtyping defines specificity |
| ROUTE-UNAMBIGUOUS | every admitted runtime tuple has one least arm |
| ROUTE-MEET | unordered overlapping domains require an explicit meet |
| ROUTE-MONOTONE | more-specific arms return subtypes |
| ROUTE-GENERIC-UNIFORM | one set has one equivalent generic binder shape |
| ROUTE-INSTANTIATE-FIRST | G is fixed before arm selection |
| ROUTE-RUNTIME-SELECT | runtime chooses the least admitting arm |
| ROUTE-COVER | static packs are fully covered |
| ROUTE-RESULT | static result is the union of least-covering results |
| ROUTE-DYNAMIC-ARGUMENT | Dynamic slots are checked at runtime |
| ROUTE-SHADOW | inheritance shadowing follows domain subtyping |
| ROUTE-FINAL-INHERITANCE-ONLY | final prevents replacement, not mediation |
| ROUTE-IMPL-ARMS | applicable impl behavior contributes ordinary arms |
| ROUTE-SUB | route-set subtyping is semantic call-domain coverage |
| ROUTE-METHOD-ARM | Method denotes one arm |
| ROUTE-STUB-ENTRY | proxy synthesis creates one physical trampoline per routable entry |
| ROUTE-STUB-LOGICAL-ARMS | generated proxies retain one logical Method arm per exposed arm |
| ROUTE-XFORM-EXPOSED-SELECT | transforming proxies select mapped exposed arms, not source arms |
| ROUTE-MAP-PROVENANCE | mapping retains compiler-owned source-to-mapped arm correspondence |
| ROUTE-TARGET-RESELECTS | proceed/forward perform new live target selection |
| ROUTE-MAP | mapped sets pass ordinary admission |
| ROUTE-REFLECT-SAME-KERNEL | reflection shares inference and arm selection |
| ROUTE-ADMISSION-LIMIT | over-budget candidate sets are rejected |
