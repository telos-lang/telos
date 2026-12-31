# Behavioral surfaces and protocols

Status: **authoritative for Telos NEXT**, ratified 2026-11-16; amended 2026-11-30.

A behavioral surface is a selector-keyed structural row of callable contracts.
It says what operations a value may receive from a particular viewer. It does
not identify a class implementation, trait witness, method body or dispatch
world.

Protocols are transparent structural surface types. Nominal classes and other
behavior-bearing types project viewer-relative surfaces.

This document owns surface formation, row operators, access-relative
projection, the universal reserved base and structural surface subtyping.
Route-set contracts inside entries are defined by [route-sets.md](route-sets.md).

The intrinsic traits defined here are language-level type vocabulary: they are publicly nameable in generic APIs and constraints. Where a trait is marked compiler-derived/sealed, public use does not imply user-defined implementation authority.

## Protocol rows

A protocol row contains:

- zero or more exact-selector entries;
- zero or more symbolic rest-capable entries;
- an open or closed extension tail;
- one implicit universal routed base supplied by `Any`.

Exact entries are keyed by the exact `Selector` values in
[selectors.md](selectors.md). Rest entries retain one symbolic
`DispatchRoute::RestMethod`.

Conceptually:

```telos
protocol Renderer {
  render(_ node: Node) -> Image
  render(_ node: DebugNode) -> DebugImage
  flush?() -> Void
  ...
}
```

is a structural row. The name `Renderer` is an alias for that row; protocol
membership is subtyping, not nominal trait conformance.

- **PROT-STRUCTURAL.** Protocols are structural types.
- **PROT-NOT-CONFORMANCE.** Protocol membership uses `<:`; protocols do not
  gain user-written `|=` conformances.
- **PROT-REGULAR.** A recursive protocol is admitted only when it has finitely
  many distinct unfoldings.
- **PROT-COINDUCTIVE.** Recursive surface comparison is coinductive over
  interned cyclic row graphs.
- **PROT-TAIL.** A protocol may have a closed extension tail, an anonymous open
  tail `...`, or a captured row-variable tail.
- **PROT-EXACTNESS.** Closing a protocol closes only its extension tail. The
  universal `Any` base remains present.

## Callable shape primitives

A monomorphic callable contract has one complete argument pack and one result:

```telos
/// Compiler-derived for every monomorphic callable type, including an exact
/// specialization of a rest-capable declaration.
intrinsic trait CallShape {
  type Arguments: CompletePack<Type>
  type Result
}
```

`CallShape` is the projection interface used after route generic arguments
have been fixed and a single callable shape exists. A multi-arm route set does
not itself conform to `CallShape`; `Applies` derives one call-specific
`CallShape` from coverage.

Typed exact Method machinery also uses the closed one-entry protocol primitive:

```telos
/// Closed protocol form whose only extension entry is required Sel with arm
/// contract F, plus the implicit universal root base.
intrinsic type OneEntry<Sel: Selector, F>: Protocol
```

`OneEntry` is the compiler representation of the fragment produced by
SURF-PICK-EXACT-CLOSED when one exact arm contract is supplied directly. It is
not a new selector or route-set identity.

- **SURF-CALLSHAPE-MONOMORPHIC.** CallShape describes exactly one instantiated
  callable argument/result shape.
- **SURF-CALLSHAPE-NO-ROUTESET.** A multi-arm route set gains no fabricated
  CallShape before coverage/selection produces one.
- **SURF-ONEENTRY-CLOSED.** OneEntry is a closed one-entry extension protocol
  plus the universal root base.

## Behavioral projection

```telos
intrinsic trait Behavioral {
  type Surface |= Protocol
  type Associated |= Protocol
}
```

The compiler derives `Behavioral` for behavior-bearing types.

`T::Surface` is the instance/dot-dispatch surface of `T` as seen from the
module whose source text evaluates that projection.

`T::Associated` is the associated/`::` callable surface: constructors,
variants and associated singleton getters. It is not dot dispatch on a type
object.

- **SURF-DERIVED.** User code cannot implement `Behavioral`.
- **SURF-ACCESS-RELATIVE.** A behavioral projection contains exactly the
  members visible to the evaluating viewer, subject to ordinary language
  access rules.
- **SURF-NO-AUTHORITY-FROM-TYPE.** Passing or reifying a surface never grants a
  viewer access it did not possess when that surface/capability was formed.
- **SURF-NEVER-NOT-BEHAVIORAL.** `Never` has no behavioral surface. Bottom
  subtyping is primitive rather than a fabricated empty behavior.

## The implicit routed `Any` base

Every protocol row carries the same implicit universal routed base. This base
is not copied into source protocol syntax.

The closed reserved selector set is:

| Selector | Root contract |
|---|---|
| `class` | universal class/behavior reflection contract |
| `toString` | `() -> String` |
| `==(_)` | `(Any) -> Bool` |
| `!=(_)` | `(Any) -> Bool` |
| `matches(_)` | `(Any) -> Bool` |
| `send(_, with)` | the proven typed-send contract in [typed-dispatch.md](typed-dispatch.md) |
| `doesNotUnderstand(_)` | the generic typed dNU contract in [typed-dispatch.md](typed-dispatch.md) |
| `methodFor(_)` | the observational MethodDescriptor query in [callable-reflection.md](callable-reflection.md) |

The set is normative. Adding or removing a reserved selector is a language-spec
change.

`Object#name` is not part of the base and is not reserved. A user type may
declare an ordinary `name` operation. `hash` is not universal and is not
reserved; it belongs to types that provide the hashing capability.

The compiler-owned operations `is`, `===`, infix `matches` / `not matches`,
and the infix `x understands selector-or-pattern` predicate have no ordinary
surface entry. They are therefore outside both the reserved routed set and
ordinary proxy/forward synthesis. `understands` is specified as syntax in
[selectors.md](selectors.md); `matches` / `not matches` are specified in
[../matching/match-predicate.md](../matching/match-predicate.md). They are not
`Any` methods. Explicit dot-send `.matches(_)` remains ordinary non-refining
routed method dispatch.

- **ROOT-RESERVED-SET.** Reservedness is decided by exact selector identity,
  not by the runtime class that happened to declare an implementation.
- **ROOT-SEALED.** The reserved selectors `class`, `send(_, with)` and
  `methodFor(_)` are semantically sealed. Their compiler/VM semantics are part
  of the language and user declarations cannot replace, specialize or add
  route arms to those root entries. Reserved selectors outside this sealed
  subset remain ordinary customizable behavior subject to
  ROOT-CONTRACT-STABLE.
- **ROOT-SEALED-SEMANTICS.** Sealing is stronger than signature stability.
  Compiler reasoning may rely on the defined semantics of a sealed operation,
  not merely on an equivalent callable type. In particular typed `send`
  performs ordinary proven-send semantics.
- **SURF-UNDERSTANDS-INTRINSIC.** `x understands rhs` is a separate
  compiler-owned predicate over the viewer-relative effective surface. Exact
  selector RHS uses `Resolve`; selector-pattern RHS tests for a required
  matching fragment. Because it is not routed behavior, user code cannot forge
  its result by overriding a root member.
- **ROOT-CONTRACT-STABLE.** The effective callable contract of a non-sealed
  reserved selector must remain semantically equivalent to its root contract
  over the root domain. A subtype may add route specialization only when the
  resulting admitted route set accepts exactly the same universal call domain
  and has the same caller-visible result function. The specialization may
  change which implementation runs; it may not change what the universal
  surface promises. Sealed entries satisfy this invariant by construction.
- **ROOT-PROXY-LOCAL.** A generated Proxy or attenuated capability answers every
  reserved selector on the proxy value itself. No reserved selector gets a
  target-forwarding or interception stub.
- **ROOT-NO-UNWRAP.** Reserved reflection/query operations expose the proxy's
  own generated behavior and never recover its hidden target or interceptor.
- **ROOT-CLOSED-WITH-PROTOCOL.** Closing a protocol does not remove the reserved
  base.

This fixed base is what makes `P::Closed` usable as a capability type: a
capability can remove all extension authority while retaining harmless
universal operations on the capability object itself.

## Surface entries

An exact entry contains:

```text
selector
presence: Required | Optional
route set
routable: Bool
```

A symbolic rest entry contains:

```text
DispatchRoute::RestMethod(...)
presence
declared route contract
routable
```

`routable` is false for the reserved root set and for compiler-owned
operations that are not ordinary methods. It is not a user-settable modifier.

Finality and `const` are **not** part of structural row identity. Reflection
may report whether an implementation declaration is final or const, but two
protocol contracts do not differ merely because implementation metadata differs.

- **SURF-ENTRY-CONTRACT.** The callable/route contract is the semantic type of
  an entry.
- **SURF-FINAL-NOT-STRUCTURAL.** `final` is implementation/declaration
  metadata and does not participate in protocol equality, protocol subtyping,
  interception eligibility or surface mapping.
- **SURF-CONST-NOT-STRUCTURAL.** `const` is implementation/static-evaluation
  metadata, not a behavioral surface obligation. It does not participate in
  protocol equality, protocol subtyping, route coverage or surface mapping.
  A static-evaluation site that requires const execution must prove that
  eligibility separately from ordinary behavioral subtyping.
- **SURF-ROUTABLE-DERIVED.** Routability is compiler-derived from selector kind
  and the reserved-root rules.

## Exact and rest resolution

```telos
intrinsic trait Protocol {
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  intrinsic type Resolve<Sel: Selector>: FieldLookup
  ...
}
```

`Lookup` considers exact entries only.

`Resolve` first performs exact lookup and then considers symbolic rest
entries in their admitted precedence order.

A rest resolution returns the callable route specialized to the incoming exact
selector shape. The exact selector remains the call selector.

- **SURF-REST-SYMBOLIC.** Rest declarations remain symbolic in rows.
- **SURF-REST-EXACT-DOMAIN.** Resolving a rest declaration produces a contract
  for the exact incoming selector.
- **SURF-REST-ORDER.** Exact lookup precedes rest lookup.
- **SURF-REST-OPERATORS.** Row operators preserve symbolic rest acceptance
  without enumerating infinitely many exact selectors.

## Row operators

The compiler provides row primitives:

```telos
intrinsic trait Protocol {
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  intrinsic type Resolve<Sel: Selector>: FieldLookup

  intrinsic type Pick<P: SelectorPattern>: Type
  intrinsic type Omit<P: SelectorPattern>: Type
  intrinsic type Merge<Other>: Type where Other |= Protocol
  intrinsic type Override<Other>: Type where Other |= Protocol
  intrinsic type Optional<P: SelectorPattern>: Type
  intrinsic type AllOptional: Type
  intrinsic type Closed: Type
  intrinsic type Open: Type
  intrinsic type Requirements: Type

  intrinsic type MapResults<F: Type -> Type>: Type
  intrinsic type MapArguments<F: Type -> Type>: Type
}
```

All row operators return protocol forms.

### Pick and Omit

`Pick` retains matching extension entries and the implicit reserved base.
`Omit` removes matching extension entries but never removes the reserved
base.

When an exact selector is known to resolve to a required entry,
`Pick<SelectorPattern.exactly(sel)>` is the closed one-entry extension
fragment for the route at that exact selector shape, plus the implicit root
base.

- **SURF-PICK-EXACT-CLOSED.** An exact known pick closes its extension tail.
- **SURF-PICK-REST-SPECIALIZES.** Picking an exact selector handled by a rest
  declaration yields that exact selector's specialized route contract.

### Merge and Override

`Merge<A,B>` is the structural union of extension entries and rejects a
shared selector/rest domain whose contracts are not semantically equivalent.

`Override<A,B>` is the structural union in which `B` supplies the shared
extension entry.

Both preserve the implicit reserved base.

### Optional

`Optional<P>` marks the selected extension entries optional. Presence belongs
to the whole selector entry, not to individual route arms.

### Closed

`Closed` closes the extension tail. It does not strip the root base.

### Open

`Open` replaces the extension tail with an anonymous open tail (`...`),
including when the original tail was closed or captured. It preserves all
explicit extension entries, their presence and route contracts, and the
implicit reserved base. It does not resolve or enumerate an unknown tail.

### Requirements

`Requirements` removes explicitly optional extension entries, exact and
symbolic rest alike. It preserves required entries unchanged, the existing
tail (including a captured row variable), and the implicit reserved base.
It does not promote optional entries, assert absence from an open tail, or
recursively rewrite protocol types appearing inside argument/result contracts.
Ordinary exact-then-rest resolution applies to the resulting row; removal of
an optional exact entry does not suppress a retained required rest domain.

### Projection laws and coverage

For every well-formed protocol `S`, the following are semantic type
identities (not executable expressions):

| Projection | Normal form |
|---|---|
| `S::Open::Open` | `S::Open` |
| `S::Closed::Closed` | `S::Closed` |
| `S::Open::Closed` | `S::Closed` |
| `S::Closed::Open` | `S::Open` |
| `S::Requirements::Requirements` | `S::Requirements` |
| `S::Requirements::Open` | `S::Open::Requirements` |
| `S::Requirements::Closed` | `S::Closed::Requirements` |

`A <: S::Requirements::Open` expresses required-contract coverage using
ordinary structural subtyping. It checks every retained exact and symbolic
rest contract by the ordinary route variance/coverage rules. Extra source
selectors and optional entries of the requested surface impose no additional
obligation. It does not imply `A <: S::Closed`, nor grant authority or change
the source value.

- **SURF-OPEN-TAIL.** Open replaces the tail with the anonymous open tail,
  without changing explicit entries or the reserved base.
- **SURF-REQUIREMENTS.** Requirements removes optional extension entries;
  it neither promotes them nor changes the tail or retained contracts.
- **SURF-PROJECTION-LAWS.** Open, Closed and Requirements obey the identities
  above on concrete, symbolic and regular recursive protocol forms.
- **SURF-PROJECTION-SYMBOLIC.** Unresolved projections remain symbolic with
  their protocol bounds and outstanding obligations. Reduction preserves
  selector identity, generic binders, rest topology and recursive references;
  normalization uses canonical finite row graphs, not infinite unfolding.
  Declaration metadata (including finality and const eligibility) remains
  separate from row identity. Viewer/authority provenance remains on proofs,
  not on transparent protocol identity.
- **SURF-COVERAGE-SUBTYPE.** Required-contract coverage uses ordinary subtype
  evidence against Requirements::Open. No intrinsic call site or user-defined
  declaration may reinterpret the meaning of a closed subtype obligation.
- **SURF-PROJECTION-REIFIED.** Reified and persisted forms preserve the same
  normalized row identities and symbolic obligations; they cannot substitute
  Dynamic or fabricate missing proof evidence.

For example, a closed row containing required `read()` and `write(_)`
is not a subtype of a closed row containing only `read()`, but it is a
subtype of that reader row's `Open` projection. A requested optional
`flush()` imposes no obligation under `Requirements::Open`. Missing or
incompatible required entries still fail the subtype judgment.

### Uniform mapping

`MapResults<F>` rebuilds every routable extension arm with `F` applied to
its result type.

`MapArguments<F>` rebuilds every routable extension arm with `F` applied
slotwise to its argument pack. Labels, exact selector, generic binder, generic
bounds, rest topology and setter assigned-value position are preserved.

The reserved root base is never mapped.

There is no finality exception.

The result is a type only if the rebuilt route sets satisfy every ordinary
formation rule in [route-sets.md](route-sets.md).

- **SURF-MAP-ROOT-STABLE.** Uniform maps leave the reserved base unchanged.
- **SURF-MAP-UNIFORM.** Each non-reserved arm is mapped pointwise by the same
  type function.
- **SURF-MAP-RECIPE.** Any map whose identity must survive reification,
  generated proxy synthesis or artifacts is represented by the canonical
  intensional recipe specified in
  [type-map-recipes.md](type-map-recipes.md); dispatch never relies on
  extensional equality of independent type functions.
- **SURF-MAP-ADMITTED.** Mapping does not inherit well-formedness merely from
  its source. The mapped route sets must independently be admitted.
- **SURF-MAP-PROVENANCE.** The mapping derivation retains a canonical
  source-to-mapped arm correspondence for every rebuilt arm. That provenance
  is compiler-owned derivation evidence: it is not part of transparent
  protocol structural equality and cannot be reconstructed by reverse-searching
  an equal-looking exposed row.
- **SURF-MAP-NO-REKEY.** Mapping preserves source-to-mapped arm correspondence
  by construction. No `Rekey` operator exists.
- **SURF-MAP-CONST.** Surface mapping maps callable contracts, not const
  eligibility. A generated mapped implementation is not promised const merely
  because its source arm was const.

The convenience aliases use explicit names for the kind they consume. A name
ending in `Surface` takes an already-formed `Protocol`; a name ending in
`Of` first projects the behavior-bearing type's viewer-relative surface.

```telos
type SurfaceOf<T> = T::Surface

type AssociatedSurfaceOf<T> = T::Associated

type PickSurface<S, P: SelectorPattern> = S::Pick<P>
type OmitSurface<S, P: SelectorPattern> = S::Omit<P>
type ClosedSurface<S> = S::Closed
type OpenSurface<S> = S::Open
type RequirementsSurface<S> = S::Requirements

type MapResultsSurface<S, F: Type -> Type> =
  S::MapResults<F>

type MapArgumentsSurface<S, F: Type -> Type> =
  S::MapArguments<F>

type TransformedSurface<S, FA: Type -> Type, FR: Type -> Type> =
  S::MapArguments<FA>::MapResults<FR>

type PickOf<T, P: SelectorPattern> =
  SurfaceOf<T>::Pick<P>

type PickAssociatedOf<T, P: SelectorPattern> =
  AssociatedSurfaceOf<T>::Pick<P>

type OmitOf<T, P: SelectorPattern> =
  SurfaceOf<T>::Omit<P>

type ClosedOf<T> =
  SurfaceOf<T>::Closed

type OpenOf<T> =
  SurfaceOf<T>::Open

type RequirementsOf<T> =
  SurfaceOf<T>::Requirements

type TransformedOf<T, FA: Type -> Type, FR: Type -> Type> =
  TransformedSurface<SurfaceOf<T>, FA, FR>
```

The `...Surface` aliases require their `S` argument to satisfy `Protocol`.
`TransformedSurface` is the exposed protocol used by transforming proxies.

## Structural equality

Two protocol forms are the same type when their normalized structural rows are
equal, including:

- the same required/optional exact entries;
- semantically equal route-set contracts;
- the same symbolic rest acceptance/contracts;
- equivalent recursive structure;
- equivalent extension tails.

The implicit reserved base is common to all protocol forms and therefore need
not be duplicated in the row payload.

- **PROT-STRUCTURAL-EQ.** Equal normalized rows are one protocol type.
- **PROT-ROOT-IMPLICIT.** Root-base equality is guaranteed by
  ROOT-CONTRACT-STABLE and is not separately stored in each row.

## Surface subtyping

For protocol rows `P <: Q`:

1. every required exact extension entry in `Q` resolves in `P` with a
   route-set subtype;
2. every required symbolic rest domain in `Q` is covered by `P` with a
   compatible route at every admitted exact shape;
3. optional-entry soundness holds;
4. if `Q` is closed, `P` admits no additional extension selectors and is
   closed;
5. recursive rows satisfy the relation coinductively.

The common reserved root base requires no per-comparison width check because
its callable contract is fixed by ROOT-CONTRACT-STABLE.

Route-set subtyping is defined by [route-sets.md](route-sets.md).

- **SURF-WIDTH-SUB.** Required entries are width-subtyped by route contract.
- **SURF-ROUTE-VARIANCE.** Callable parameters are contravariant and results
  covariant; route-set subtyping lifts those rules across admitted arms.
- **SURF-OPTIONAL-SOUND.** An optional entry in `Q` is satisfied when `P`
  has a compatible required/optional entry, or when `P` is exact/closed and
  lacks it. An open `P` that lacks it does not satisfy the optional promise,
  because its hidden tail could provide an incompatible entry.
- **SURF-CLOSED-SUB.** A subtype of a closed protocol has no extension
  authority beyond that protocol.

## Nominal values and protocol surfaces

A nominal type can be used where a protocol is expected when its viewer-relative
surface is a subtype of that protocol.

This conversion does not change the runtime value and does not make the
protocol nominal.

- **SURF-NOMINAL-PROTOCOL.** `T <: P` is proven from the relevant
  viewer-relative `T::Surface <: P`.
- **SURF-VIEWER-IS-PROOF-INPUT.** The viewer is part of the proof that a nominal
  target satisfies a protocol, but is not embedded as ambient permission in a
  plain protocol type.
- **SURF-CONTRACT-NOT-AUTHORITY.** A protocol value describes a callable
  contract; it is not an authority token for non-public behavior.
- **SURF-PRIVATE-PROOF-NO-ESCAPE.** A nominal-to-protocol proof that depends on
  non-public declarations cannot silently escape into a weaker viewer as a bare
  authority grant. The destination must either have an independently valid
  accessible proof or receive an explicit authority-bearing capability.
- **SURF-CAPABILITY-CAPTURE.** Intentional delegation of non-public behavior is
  represented by an authority-bearing capability under
  [authority.md](authority.md), not by hidden permission inside a plain
  structural value.

A structural nominal-to-protocol judgment is parameterized by its **proof
viewer**. When a bare value is exposed under a weaker destination view, the
checker validates that the promised protocol is still satisfied by the
behavior visible under that destination's access rules. This check is
required across public returns, properties, generic instantiation, exported
storage and other boundaries that could otherwise export a privileged-only
witness. For an unrestricted public interface the destination view is the
public view; a local proof is not portable evidence simply because `Protocol`
rows are structurally equal. The [authority export judgment](authority.md)
controls deliberate bounded delegation by generated proxy/capability values.

- **SURF-EXPORT-PROOF-VIEWER.** A proof involving non-public nominal behavior
  is exportable as a bare Protocol only if its required members are
  independently available under the destination's permitted view; generic
  and container composition cannot bypass this check.

## Derived selector membership

The compiler derives selector-membership evidence from surfaces:

```telos
intrinsic trait Responds<Sel: Selector> {
  type Route
}

intrinsic trait Understands<Sel: Selector> {
  type Route
}

intrinsic trait UnderstandsPattern<P: SelectorPattern> {
  type Surface |= Protocol
}

intrinsic trait Accepts<
  Sel: Selector,
  G: PositionalPack<Type>
> {
  type Route |= CallShape
}

intrinsic trait Applies<
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
> {
  type Route |= CallShape
}
```

Meanings:

- `Responds<Sel>`: required exact entry exists. This remains an internal/type-
  level exact-entry fact; it is not exposed as a root runtime Boolean method;
- `Understands<Sel>`: exact or rest resolution yields a required entry and is
  the evidence produced by an exact `x understands selector` predicate;
- `UnderstandsPattern<P>`: the effective surface contains at least one
  required operation in the pattern domain; its `Surface` projection is the
  matching fragment and does not prove arbitrary-selector callability;
- `Accepts<Sel,G>`: the route can be instantiated with exactly `G`;
- `Applies<Sel,G,A>`: the instantiated route set covers the static pack
  `A` and produces the route/result contract defined by route coverage.

A pattern witness is existential over **required effective** operations:
there must exist at least one exact selector matched by `P` whose
exact-then-rest resolution in the given viewer and DispatchWorld yields a
required visible entry. A symbolic rest declaration may witness existence
only if its admitted exact-selector domain intersects `P` nontrivially
after effective exact-entry precedence and relevant conditional guards.
A candidate that is merely optional, inaccessible, available only through
an unknown open row tail, or supported by an unproved conditional guard is
not positive evidence. A matching fragment may be represented symbolically;
the compiler must not enumerate infinitely many rest selectors.

- **SURF-UNDERSTANDS-REQUIRED-WITNESS.** Pattern evidence requires a real
  admitted required matching operation after visibility, condition and
  exact-before-rest rules, not an optional/unknown textual match.
- **SURF-UNDERSTANDS-EXISTENTIAL-ONLY.** Matching-fragment evidence cannot be
  upgraded to `Accepts`/`Applies` for an arbitrarily chosen exact selector.

These intrinsic traits are part of the public language-level type vocabulary. User code may name them, project their associated types where permitted, and require them in generic `where` clauses. Their evidence remains compiler-derived and sealed: user code cannot implement, fabricate, or override them.

- **SURF-INTRINSIC-PUBLIC.** Dispatch evidence traits are publicly nameable language-level types for generic programming.
- **SURF-INTRINSIC-SEALED.** Public nameability does not permit user-defined evidence implementations.

User implementations are forbidden.

- **SURF-DERIVED-ONLY.** `Behavioral`, `Protocol`, `Responds`,
  `Understands`, `UnderstandsPattern`, `Accepts` and `Applies` are
  compiler-derived evidence.
- **SURF-ASSUMED.** Generic code may assume such evidence in a `where` clause.
  An unresolved row variable may keep a proof stuck until instantiation.
- **SURF-UNDERSTANDS-WORLD-GUARD.** Runtime `understands` flow evidence is
  guarded by the DispatchWorld in which the predicate was evaluated, or by an
  equivalent compatibility certificate, as specified by
  [worlds.md](worlds.md).

## Access and viewer semantics

The same source type may project different surfaces to different viewers.
That is intentional: surface projection is an access query.

The viewer rules are:

| Operation | Viewer |
|---|---|
| `T::Surface` / `T::Associated` in source | module whose text contains the projection |
| ordinary member send | lexical module of the send site |
| `x understands rhs` | lexical module of the predicate expression |
| `Proxy`, transformation and attenuation creation | creating call-site module |
| family/method acquisition | acquisition site's module |
| public `TypeDescriptor` subtype query without explicit viewer | public view |
| privileged viewer-relative reflection | explicitly supplied authorized viewer |

- **VIEW-ACCESS-ONLY.** Viewer identity determines which declarations are
  visible; it does not change their semantic type.
- **VIEW-NO-CACHED-PERMISSION.** A descriptor or cache created by a privileged
  viewer is not itself permission to perform a later privileged operation.
- **VIEW-WORLD-SAFE.** Behavior-sensitive cached surface information is
  world-owned, world-keyed or world-guarded.
- **SURF-REIFIED-AGREES.** For one viewer and one dispatch world, static
  projection and reflected surface observation agree.

## Reflection

A reflected surface preserves semantic contracts, not source lookup tricks.

Conceptually:

```telos
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  routes: PositionalPack<RouteDescriptor>,
  routable: Bool,
  isFinal: Bool,
)

intrinsic data RestSurfaceEntry(
  route: DispatchRoute,
  presence: Presence,
  declaration: RouteDescriptor,
  routable: Bool,
  isFinal: Bool,
)
```

`isFinal` is implementation metadata only. It has no effect on structural
row equality/subtyping, proxy mapping or interception.

A reflected protocol row also reports its extension-tail state and its viewer
context where the reflection API is viewer-relative.

Runtime code that needs the same observational question as the compiler-owned
`understands` operator uses explicit reflection rather than an overridable
root method:

```telos
impl SurfaceDescriptor {
  native resolves(_ selector: Selector) -> Bool
  native matches(_ pattern: SelectorPattern) -> Bool
}
```

`resolves` uses exact-then-rest resolution. `matches` reports whether at
least one required visible operation lies in the pattern domain. These are
reflection queries only: they do not inject compile-time flow evidence into an
already type-checked caller.

- **SURF-REFLECTION-CONTRACT.** Reflection reports the same normalized route
  contracts used by static surface reasoning.
- **SURF-REFLECTION-FINAL-METADATA.** Visible finality may be reported, but is
  never treated as a structural type distinction.
- **SURF-REFLECTION-CONST-METADATA.** Visible const eligibility may be reported
  as arm metadata, but is never treated as a structural surface distinction.
- **SURF-REFLECTION-ROOT.** Reserved base entries may be presented explicitly
  by reflection, but their semantic contracts are the fixed root contracts.

## Invariants

| ID | Statement |
|---|---|
| PROT-STRUCTURAL | protocols are structural surface types |
| SURF-CALLSHAPE-MONOMORPHIC | CallShape denotes one instantiated callable shape |
| SURF-ONEENTRY-CLOSED | OneEntry is a closed exact one-entry protocol form |
| PROT-TAIL | surface extension tails may be open, closed or captured |
| PROT-REGULAR | recursive protocols have finitely many distinct unfoldings |
| PROT-COINDUCTIVE | recursive surface comparison is coinductive |
| SURF-ACCESS-RELATIVE | behavioral projection is viewer-relative |
| ROOT-RESERVED-SET | the routed universal reserved selectors are a closed normative set |
| ROOT-SEALED | class/send/methodFor have compiler-defined non-replaceable semantics |
| SURF-UNDERSTANDS-INTRINSIC | understands is a compiler-owned surface predicate, not routed behavior |
| ROOT-CONTRACT-STABLE | customizable reserved selectors retain the universal caller-visible contract |
| ROOT-PROXY-LOCAL | proxies answer reserved selectors on themselves |
| SURF-FINAL-NOT-STRUCTURAL | finality is metadata, not row identity |
| SURF-CONST-NOT-STRUCTURAL | const is metadata, not a behavioral surface obligation |
| SURF-REST-SYMBOLIC | rest declarations remain symbolic |
| SURF-REST-EXACT-DOMAIN | rest resolution specializes to an exact selector |
| SURF-PICK-EXACT-CLOSED | known exact picks close their extension fragment |
| SURF-MAP-ROOT-STABLE | uniform maps never rewrite the reserved base |
| SURF-MAP-RECIPE | reified maps use canonical intensional recipes |
| SURF-MAP-ADMITTED | mapped route sets must independently satisfy route formation |
| SURF-MAP-PROVENANCE | mapping derivations retain compiler-owned source-arm correspondence |
| SURF-MAP-NO-REKEY | mapped-arm correspondence is retained, never reverse-reconstructed |
| PROT-STRUCTURAL-EQ | normalized equal rows are one type |
| SURF-WIDTH-SUB | protocol subtyping is structural width + route subtyping |
| SURF-OPTIONAL-SOUND | optional absence is proof only on an exact/closed subtype |
| SURF-OPEN-TAIL | Open replaces only the extension tail with an anonymous open tail |
| SURF-REQUIREMENTS | Requirements removes optional entries while retaining the tail |
| SURF-PROJECTION-LAWS | Open, Closed and Requirements obey the specified normalization identities |
| SURF-PROJECTION-SYMBOLIC | unresolved projections retain symbolic bounds and proof obligations |
| SURF-COVERAGE-SUBTYPE | coverage is ordinary subtyping against Requirements::Open |
| SURF-PROJECTION-REIFIED | reification and artifacts preserve projection semantics |
| SURF-CLOSED-SUB | a subtype of a closed surface carries no additional extension selectors |
| SURF-CONTRACT-NOT-AUTHORITY | structural surface contracts do not grant non-public execution authority |
| SURF-PRIVATE-PROOF-NO-ESCAPE | private structural proof cannot silently become cross-view authority |
| SURF-DERIVED-ONLY | surface membership evidence is compiler-derived only |
| SURF-UNDERSTANDS-WORLD-GUARD | runtime understands refinement is world-guarded |
| SURF-REIFIED-AGREES | static and reflected surfaces agree for viewer + world |
