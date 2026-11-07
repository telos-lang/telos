# Route sets: type overloading

Status: ratified within the future proposal on 2026-11-06. Builds on
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md),
[families.md](families.md), [methods.md](methods.md), [reflection.md](reflection.md),
[typed-interception.md](typed-interception.md), [core-traits.md](core-traits.md),
[final-members.md](final-members.md), [conversions.md](conversions.md) and
[reified-types.md](reified-types.md). Those documents carry the
changes listed under [Amendments](#amendments).

A selector may have several typed **arms**. Together they form its **route set**, the type of
its one surface entry. The exact receiver specialization and world fix the effective route set, and the reified types of the
arguments choose the arm. Arm choice lowers to one real method, so no dispatch path is added
(P1).

```telos
class Builder {
  add(_ node: Expr) -> ExprId { … }
  add(_ node: Stmt) -> StmtId { … }
}

let e: Expr = next()
builder.add(e)                // ExprId
let u: Expr | Stmt = next()
builder.add(u)                // ExprId | StmtId
let d: Dynamic = next()
builder.add(d)                // same arm choice; no admitting arm raises TypeError
```

## Dispatch worlds

A `DispatchWorld` is the coherent behavior snapshot used by one live send.
It contains, or refers to, the behavior tables, route sets, conditional
applicability, finality, trait-provided behavior and proxy metadata needed to
resolve that send. It is a runtime authority, distinct from a viewer's static
surface and from a compiler analysis snapshot.

- **WORLD-IMMUTABLE.** A published world and its behavior indexes do not change.
- **WORLD-ATOMIC-PUBLISH.** A loader builds and validates a candidate world
  before publishing it as one operation. Failure leaves the previous world active.
- **WORLD-SEND-LATEST.** An ordinary or other live send captures the latest
  published world at its send boundary. A nested send is a new operation and
  captures its own latest world.
- **WORLD-ONE-SEND.** Every behavior-sensitive step of that send uses its
  captured world, including lookup, conditional applicability, route selection,
  access and target finality. No helper substitutes a newer world mid-send.
- **WORLD-STATIC-COMPAT.** Publication without recompilation must preserve
  already-loaded static contracts: required selector coverage, route contract
  subtyping, result covariance, monotonicity, and guarded final/direct-binding
  assumptions and certificates relied on by existing proxies and loaded code. If this cannot be established, reject the candidate and require
  recompilation or restart. Route coherence, finality and conditional metadata
  are validated before publication as well. Candidate validation must not expose
  partially installed behavior; it does not promise rollback of arbitrary user
  initialization side effects. A loader unable to stage an atomic compatible
  update safely rejects that update.
- **WORLD-GLOBAL-ARM.** Linked arms are those present in the captured world;
  a later world may add compatible arms without changing an in-flight send.
- **WORLD-METHOD-FROZEN.** An exact `Method`, `DynamicMethod` or exact bound
  method retains its acquired implementation across publication. Ordinary sends
  inside its body remain live sends.
- **WORLD-FAMILY-SNAPSHOT.** `MethodFamily` and `BoundMethodFamily` retain
  their acquired arms and implementation references across publication.
- **WORLD-FAMILY-LIVE.** Activating an ordinary virtual family is a live send
  and captures the latest world at activation.
- **WORLD-PROCEED-LIVE.** Each `Proceed` call and `forward(to:)` starts a live
  target send. An escaped `Proceed` therefore uses the world current at its call.
- **WORLD-PROXY-SHAPE.** A proxy's exposed stub shape is fixed at creation;
  each live target send uses its own invocation-time world. Publication must
  not silently expand an existing proxy's exposed shape.
- **WORLD-CACHE.** Behavior-sensitive caches are owned by, keyed by, or guarded
  by the world. This includes positive and negative lookups, route selection,
  conditional applicability, generic inference, proxy policy and reflection.
  A direct or final binding must also remain guarded or be covered by a proven
  compatible publication. World-local identifiers are not portable identities.

These are proposed semantics, not a claim that the current VM implements
immutable worlds or compatible live publication.

## Terms

| Term | Meaning |
|---|---|
| Arm | One typed declaration under a selector: its slot pack, result, binder and body |
| Arm pack | The arm's complete parameter pack, for example `Pack<Expr>` |
| Route set | All arms effective for one selector on one class or surface |
| Multi-arm | A route set with two or more arms |
| Head | The synthesized method that a multi-arm selector's dictionary entry holds |

The levels of callable resolution are:

| Level | Example | Chosen by |
|---|---|---|
| Pattern | `#add(...)` | Static reference syntax |
| Selector | `#add(_)` | Send shape, statically |
| Route set | `{Expr → ExprId, Stmt → StmtId}` | Exact receiver and world, late-bound |
| Arm | `add(_: Expr)` | Reified argument types |

- **ROUTE-CONCEPTUAL.** An arm is not a selector. `add(_: Expr)` has no selector literal,
  `Selector` value, symbol or dictionary key. Types name an arm by `(selector, arm pack)`.

## Model

- **ROUTE-ENTRY.** A selector has one row entry. Its route is a callable intersection:
  `((Expr) -> ExprId) & ((Stmt) -> StmtId)`. Row key uniqueness and every row law stand.
- **ROUTE-RECEIVER-FIRST.** The receiver's nominal class locates candidates; its exact specialization and captured world fix the effective route set before arm choice. A subclass's set therefore beats a superclass's set, even
  if the superclass has a more specific arm for those arguments, unless that arm is inherited
  into the subclass's set.
- **ROUTE-RUNTIME-SELECT.** Every send kind runs the least arm admitting the reified argument
  types. Static types never change which arm runs; they only prove and optimize. Adding an
  annotation or an import can't change the arm.
- **ROUTE-NO-USER-CODE.** Admission is REIFY-TYPETEST on each slot. Selection runs no Telos code.
  An `any Tr` argument is tested as its underlying value. A proxy is tested as its exact generated type; its promised protocol may admit it, while the nominal target does not.
- **ROUTE-ARGUMENT-ORDER.** Arguments are evaluated once, left to right, before selection.
- **ROUTE-NO-RESULT-SELECT.** Results and expected types never select an arm. Arms with equal
  packs are duplicates and a compile error.
- **ROUTE-NO-CONVERSION.** Implicit conversions never take part in selection. `add(1)` reaches a
  `Float` arm only if `Int <: Float`, which is false.
- **ROUTE-SINGLE-UNCHANGED.** A one-arm selector has no head. Its typing, dispatch, entry
  checks and layout are as specified elsewhere. A conditional one-arm entry has a guard but
  still no head (COND-ENTRY).

## Lowering

- **ROUTE-HEAD-LOWERING.** The dictionary entry of a multi-arm selector is a head: a real method
  whose meaning is a compiler-owned type match over arm bodies.

  ```telos
  // Conceptual.
  add(_ node: Expr | Stmt) -> ExprId | StmtId {
    match node { e: Expr => arm0(e); s: Stmt => arm1(s) }
  }
  ```

- **ROUTE-ARM-CODE.** Arm bodies are code objects referenced by the head. They have no dictionary
  entry, so SEL-RUNTIME-UNCHANGED holds.
- **ROUTE-HEAD-PER-CLASS.** A class has its own head only if its effective set differs from its
  superclass's. Otherwise it inherits the head by ordinary lookup.
- **ROUTE-OPT-NOT-SEMANTICS.** Decision trees, caches and direct binding must produce exactly the
  arm that the type match would.

## Selection

For arguments with reified types `V…`, an arm admits them when every slot's substituted parameter
type is a supertype of its `V`. Substitution uses the receiver's reified type arguments
(REIFY-ENTRY-SUBST) and the route's `G` (ROUTE-INSTANTIATE-FIRST).

- **ROUTE-LEAST.** The admitted arms have one least element under ROUTE-SPECIFIC.
  ROUTE-UNAMBIGUOUS guarantees this: two admitted arms can't be disjoint, so they are ordered or
  have a meet arm, which also admits.
- **ROUTE-SPECIFIC.** Arm `a` is at least as specific as `b` when `a`'s pack is pointwise a subtype
  of `b`'s pack.
- **ROUTE-CONDITIONAL-GUARD.** An arm from a conditional `impl` is a candidate only if its `where`
  clause holds at the receiver's reified type arguments. A guard is decided per receiver `TypeId`.
  This holds for one-arm entries too (COND-ENTRY).
- **ROUTE-MISS-TYPEERROR.** If candidate arms remain at the receiver's `TypeId` and none admits, the
  send raises `TypeError(site: Argument(selector, slot))`, except in a probe frame
  (OP-ROUTE-DECLINE). `slot` is the first slot, in slot order, at which no arm that admitted all
  earlier slots admits. If *no* candidate remains, because every arm's guard is false, the selector
  is a miss at this `TypeId` and reaches dNU. A candidate arm that doesn't admit never reaches dNU
  (DSP-DNU-ONLY-ON-MISS).

### Conditional members at runtime

`Pair<Int, Int>` and `Pair<Int, List<Int>>` may share a nominal class while having different effective entries. The nominal dictionary indexes candidates; exact receiver specialization and the captured world determine applicability.

- **COND-ENTRY / COND-DYNAMIC.** Evaluate precompiled canonical guards against the exact receiver in the send's world. A false guard removes that contribution; inherited and unconditional fallbacks remain eligible. Only a terminal absence reaches dNU.
- **COND-PROVEN.** A typed send carries the certified uniform contract and canonical evidence described by COND-UNIFORM-CONTRACT. It selects the same effective entry as a Dynamic send on the same value and world. Guard elision requires proof that it preserves that selection; static proof does not force a particular body.
- **COND-MEMO.** Guard and selection caches include world, exact receiver specialization and selector, plus generic and argument types where needed (COND-CACHE-EXACT, WORLD-CACHE).
- **COND-RESPONDS.** Ground runtime queries consume the same applicability authority. Reflection of a static surface uses its viewer-relative uniform certificate; an effective-behavior query describes the exact receiver.
- **COND-NEVER-CLASS.** A class-side send whose receiver itself is `Never` raises `TypeError`. An inhabited generic value specialized with `Never` remains subject to the ordinary uniform-contract rule.

For example, if `Option<Circle> <: Option<Shape>` but only `Shape` satisfies a conditional bound, the bound on `Shape` alone cannot certify a conditional method on `Option<Shape>`. A typed call is rejected unless another effective route uniformly covers the advertised contract. `Option<Never>::None` is included in the proof domain even though `Never` itself has no values. A Dynamic send to an exact value evaluates its exact guards and uses an applicable fallback if one exists.

## Well-formedness

Checked for every effective set: at declaration, and again at link (ROUTE-LINK-CHECK).

- **ROUTE-UNAMBIGUOUS.** Any two arms must be ordered, provably disjoint, or have a meet arm whose
  pack is equivalent to their pointwise meet.

  ```telos
  // Expr and Stmt are open traits, so a class may conform to both.
  add(_ x: Expr) -> A { … }
  add(_ x: Stmt) -> B { … }
  add(_ x: Expr & Stmt) -> A & B { … }    // required
  ```

  Diagonal overlap is treated the same way: `(A₁, B)` and `(A, B₁)`, with `A₁ <: A` and `B₁ <: B`,
  need `(A₁, B₁)`.
- **ROUTE-MONOTONE.** If `a`'s pack is a subtype of `b`'s pack, `a`'s result is a subtype of `b`'s
  result. Unordered arms' results are unrelated.
- **ROUTE-TESTABLE.** In a multi-arm set, every parameter type must be runtime-testable. These are
  rejected as a whole slot type: `Dynamic`, bare `Never`, singleton types and refinements. `Any` is
  the catch-all, and `Never` may appear as an applied type argument.
- **ROUTE-NEEDS-SLOT.** A zero-slot selector has one arm.
- **ROUTE-REST-FIXED.** Rest and labeled-rest slots are never discriminating. All arms declare equal
  rest types, and at least one other slot must differ.
- **ROUTE-NO-DEFAULTS.** Arms of a multi-arm set declare no parameter defaults, since a default would
  need a value before an arm is known.

### Disjointness

Disjointness is conservative. Whatever is not listed overlaps.

| Types | Disjoint when |
|---|---|
| Two classes or `data` types | Neither head is a subclass of the other |
| `Object` and `Value` strata | Always (TOWER-NO-CROSS) |
| Exact variants of one sum | Their variants differ |
| Sealed trait and another type | No known conformer overlaps it |
| Applied types with related heads | After upcasting to the common head, some argument is disjoint by variance (below) |
| Tuples, packs, closed records | Their shape differs, or any component is disjoint |
| Unions | Every member pair is disjoint |
| Open trait, protocol, callable type, `Any` | Never |

- **ROUTE-APPLIED-MEET.** Per type argument of a common head:
  - invariant: disjoint if the arguments aren't equivalent;
  - covariant: never disjoint, and the meet takes the meet of the arguments;
  - contravariant: never disjoint, and the meet takes the join of the arguments.

  So for covariant `Option`, `Option<Int>` and `Option<String>` meet at `Option<Never>`, which can
  be inhabited, because `None` may be reified at that type. They need an arm
  `add(_: Option<Never>)`. This guarantees a least arm instead of a runtime failure.

## Generics

- **ROUTE-GENERIC-UNIFORM.** All arms of one set have the same generic arity and equivalent bounds,
  position by position. Mixed sets, such as `add(_: List<Int>)` with `add<U>(_: List<U>)`, are
  compile errors.
- **ROUTE-RIGID.** Well-formedness treats method binders and receiver type parameters as rigid, and
  must hold at every instantiation. `add(_: T)` with `add(_: Int)` is rejected, unless `T`'s bound is
  disjoint from `Int`. `add<U>(_: U)` with `add<U>(_: List<U>)` is rejected. Use `Any` for a catch-all.
- **ROUTE-INSTANTIATE-FIRST.** `G` is fixed once and substituted into every arm, and selection then
  runs on the monomorphic arms.
  - Typed one-arm send: ordinary generic-call inference may use the language's
    normal contextual rules.
  - Typed multi-arm send: `G` is explicit or inferred from argument-side
    constraints across the covering arms, then recorded at the send site. If a
    split's covering arms infer different `G`, the send is a compile error.
  - Dynamic send: filter conditional contributions, infer one `G` from the entire
    effective set with DSP-DYNAMIC-GENERIC-INFER, substitute it in every surviving
    arm, then select the least admitting arm. No arm is retried with a different `G`.
    Canonical order is for representation, not inference or selection semantics.
- **ROUTE-G-NO-RESULT-INFER.** For a multi-arm set, the expected result type
  does not contribute constraints to `G`. Explicit type arguments,
  argument-side constraints and declared bounds fix `G` before arm
  selection. The expected type may check the completed call result, but can
  never change which arm would run.
- **ROUTE-NO-G-SELECT.** Type arguments never discriminate arms. Packs must differ.

## Typing a send

This extends step 3 of "Typing a send" in [surfaces.md](surfaces.md).

- **ROUTE-COVER.** Split the static argument pack into atoms, across union members and sealed-sum
  variants, taking the Cartesian product over slots. Each atom needs a covering arm: one whose pack
  is a supertype of the atom. Otherwise the send is a compile error, even if more specific arms exist
  below it.
- **ROUTE-RESULT.** The send's type is the union, over atoms, of the result of the least covering
  arm. ROUTE-MONOTONE makes this a sound bound for any arm that actually runs, including an arm only a
  subclass or unseen impl provides.
- **ROUTE-SPLIT-LIMIT.** Splitting is limited to 64 atoms. Beyond that the send is a compile error
  that asks for an annotation or a `match`.
- **ROUTE-DYNAMIC-ARGUMENT.** A `Dynamic` argument satisfies coverage at its slot, and its candidates
  are all arms. The result is the union over those candidates. Selection applies its check, with
  ROUTE-MISS-TYPEERROR.
- **ROUTE-INFER-SYNTH.** At a multi-arm send, each argument is synthesized with no expected type,
  unless every arm agrees on that slot's type, which then becomes the expected type. An argument that
  can't synthesize, such as an unannotated closure or an empty collection literal, is a compile error
  asking for an annotation. There is no per-arm backtracking.

The send kinds in [typed-dispatch.md](typed-dispatch.md) gain one row:

| Kind | Condition | Guarantee | Runtime cost |
|---|---|---|---|
| Selecting | proven send to a multi-arm set | arguments and result proven; arm chosen at runtime | none when directly bound, otherwise one arm selection |

A selecting send performs selection, not a check, and can't fail, because of ROUTE-COVER.

- **ROUTE-DYNAMIC.** A Dynamic send to a multi-arm set uses selection as its
  entry check, then DSP-RESULT-EXPECTS. `Message#sendTo` follows the same
  boundary checks, but its generic phase is state-sensitive:
  - nonempty `message.typeArguments` is already-fixed `G` and uses fixed-G
    resolution;
  - empty `typeArguments` lets a generic destination infer one `G` through
    DSP-DYNAMIC-GENERIC-INFER.
  `DynamicMethod#invoke` never selects (ROUTE-INVOKE).
- **ROUTE-MESSAGE-UNCHANGED.** `Message<A, R>` preserves caller `A/R`.
  `A` plays no part in arm choice. A carried fixed `G` is an input to route
  instantiation, not an arm discriminator; when absent, Dynamic inference
  fixes `G` before selection.
- **ROUTE-RESPONDS-SELECTOR.** `respondsTo` and `understands` remain selector-level, and answer `true`
  even if no arm admits some later argument, but they honor guards (COND-RESPONDS).
  `MethodTable#resolve` answers the arm question.

## Declaring arms

- **ROUTE-SAME-BODY.** Several declarations of one selector in one declaration body are arms, with no
  marker.
- **ROUTE-KINDS.**

  | Member | Multi-arm |
  |---|---|
  | Method, class-side method | yes |
  | Subscript get and set | yes |
  | Explicit setter | yes; the assigned value is a discriminating slot |
  | Module function | yes, within one module |
  | Protocol and trait requirements | yes |
  | Getter, component accessor, component setter | no (ROUTE-NEEDS-SLOT, DSP-MUTABLE-INVARIANT) |
  | Primary constructor, variant constructor | no |
  | `doesNotUnderstand` | no (DNU-GENERIC-FORM) |
  | `is`, `===`, `Behavior#>>` | no (`final intrinsic` members) |

- **ROUTE-LABELS-FIRST.** A label creates a different selector. A lint suggests labels when arms'
  bodies or results suggest different operations, not one operation over different types.
- **ROUTE-NATIVE-SHARED.** Arms marked `native` may share one native implementation. The VM still
  treats the declared arms as the route set.

  ```telos
  const native primitive +(_ other: Int) -> Int
  const native primitive +(_ other: Float) -> Float
  const native primitive +(_ other: Number) -> Number
  ```

  A shared native implementation must return each arm's result type. As with any native, this is an
  implementation obligation. Source arms each have a body.

### Modifiers

- **ROUTE-ACCESS-UNIFORM.** All arms of a set have the same access, including inherited and impl arms.
  A surface never contains part of a set for access reasons.
- **ROUTE-FINAL-UNIFORM.** `final` marks every arm of a set or none, and the entry's `final` flag
  describes the whole set. A final set admits no new arm and no shadowing arm. A subclass may mark an
  inherited selector `final` only if its own arms shadow every inherited arm.
- **ROUTE-CONST-PER-ARM.** `const` is per arm. A send in a const context requires every candidate arm
  to be `const`.
- **ROUTE-METADATA-PER-ARM.** Attributes, implementation kind and holder are per arm.


### Inheritance

A subclass's effective set starts as the superclass's set. A declaration is
classified against the inherited selector **as a whole**, not independently
for purposes of the `overload` marker.

For declared arm `P -> R`, let `Shadow(P)` be every inherited arm
`Q -> S` for which `Q <: P`. The declaration replaces every arm in
`Shadow(P)`, requiring `R <: S` for each. It coexists with all inherited
arms not in `Shadow(P)`; the resulting set is checked again under
ROUTE-UNAMBIGUOUS and ROUTE-MONOTONE.

| Relation to one inherited arm `Q -> S` | Local effect |
|---|---|
| `Q <: P` | `P` shadows `Q`; require `R <: S` |
| `P <: Q` strictly | `P` coexists as a more-specific arm |
| Disjoint | both arms coexist |
| Overlapping, unordered | both coexist; require a meet arm |

```telos
class Base { f(_ x: Circle) -> Shape { … } }
class A is Base { f(_ x: Shape) -> Circle { … } }
class B is Base { overload f(_ x: Disc) -> Circle { … } }

class PairBase {
  f(_ x: Circle) -> Shape { … }
  f(_ x: Text) -> Shape { … }
}
class Mixed is PairBase {
  overload f(_ x: Shape) -> Circle { … } // shadows Circle, coexists with Text
}
```

- **ROUTE-OVERLOAD-MARK.** `overload` is required exactly when at least one
  inherited arm of that selector survives alongside the declaration. It is
  forbidden when the declaration shadows every inherited arm, and when there
  is no inherited selector. One declaration may therefore both shadow some
  arms and coexist with others; marker legality is decided once for the whole
  inherited entry, never once per pair.
- **ROUTE-SHADOW-RESOLVED.** Arms in `Shadow(P)` leave the effective set
  before ambiguity/monotonicity is rechecked. Result covariance is required
  against every removed arm.
- **ROUTE-SUPER.** `super.add(x)` selects from the superclass's effective
  set by reified argument types. There is no next-method form. A specific arm
  is reached with `Method#invokeOn`.
- **ROUTE-OVERRIDE-SUB.** These rules ensure the subclass set remains a subtype
  of the superclass set (ROUTE-SUB).

### Impls and coherence

- **ROUTE-IMPL-ARMS.** Each `impl` member contributes an arm to its selector's set, including separate
  applications of one generic trait. `Tr<A>` and `Tr<B>` remain separate conformances.
- **ROUTE-COHERENT.** Two explicit declarations of one arm pack on one class are a compile error,
  whether from a class body or impls. An explicit arm shadows a trait-provided arm it covers. Two
  trait-provided arms with one pack from unrelated traits are a compile error, unless the class
  declares that arm. Other member precedence applies per arm.
- **ROUTE-ORPHAN.** A module may add an arm only through a trait application in which it owns the
  trait, the receiver, or a type argument. An inherent `impl` of a foreign type is rejected.
- **ROUTE-LINK-CHECK.** The resolved world, or the loader in `telos dev` and the REPL, rechecks every
  merged set before publication. The candidate merged set is checked under the
  same deterministic admission budget as declaration-time validation
  (ROUTE-RELATION-BUDGET). A semantic violation or budget exhaustion rejects
  the candidate world and leaves the previous world unchanged. A violation
  between independent modules is a link/load error naming both.
- **ROUTE-GLOBAL-ARMS.** All arms linked in the send's captured world are candidates, subject to
  conditional applicability. Impl visibility narrows only what a viewer can prove
  (SURF-CONDITIONAL). ROUTE-MONOTONE and WORLD-STATIC-COMPAT keep an unseen arm sound.
- **ROUTE-MODULE-OWNED.** A module function's set lives in one module. Imports never merge sets, and
  name conflicts stay conflicts.

## Subtyping

- **ROUTE-SUB.** Set `P` is a subtype of set `Q` when every arm `D -> R` of `Q` holds this: split `D`
  into atoms as in ROUTE-COVER, and for each atom, the least covering arm of `P` has a result that is a
  subtype of `R`.
  - Generic sets need equal arity and compare under alpha-renamed binders, with equivalent bounds
    (ROUTE-EQUAL-BOUNDS).
  - This is the only callable-intersection rule, shared by the checker and VM (REIFY-ONE-RELATION).
    For admitted route sets it is decidable under REIFY-DECIDABLE.
    Implementations may use the bounded, evictable cache of
    REIFY-RELATION-CACHE; cache lifetime is not semantic.
- **ROUTE-TAIL.** An open surface's known entry can have more arms in a subtype. The tail still lacks
  that key, so SURF-PICK-EXACT-CLOSED is unaffected.
- **ROUTE-OPTIONAL.** Presence applies to the whole entry. Optional arms don't exist individually.
- **ROUTE-MERGE.** `Protocol::Merge` remains a static error for non-equivalent sets. `Override` replaces
  the whole entry. `Pick` and `Omit` move whole entries.
- **ROUTE-PROTOCOL-EQ.** Equivalent sets are the same type regardless of source order
  (PROT-STRUCTURAL-EQ, ROUTE-CANONICAL). A protocol's entries must be well-formed.

## Complexity and admission

Route-set algebra is semantically finite and operationally bounded at the
points where a route set becomes executable. One declaration/link admission of
one effective route set uses these fixed semantic limits:

| Budget dimension | Limit |
|---|---:|
| semantic relation/admission steps | 10,000 |
| distinct relation pairs per constituent subtype query | 1,000 |
| SCC/fixed-point iterations per recursive relation round | 100 |
| reified type depth | 128 |

These values intentionally match the current canonical
`QueryBudget::default` dimensions in
`telos-semantic/src/types/outcome.rs`; route algebra does not invent a second
budget scale. They are proposal constants: changing an implementation default
does not silently amend them.

- **ROUTE-RELATION-BUDGET.** Well-formedness, overlap/meet checks, coverage,
  ROUTE-SUB, arm comparisons, atom/region expansion and nested type-relation
  work consume the deterministic budget above. Wall time and host allocation
  counts are never semantic inputs.
- **ROUTE-ADMISSION-LIMIT.** If declaration, link/load or behavioral
  publication cannot prove a candidate effective set within the limits, the
  set is rejected with a deterministic complexity diagnostic. It is never
  admitted with an unknown relation.
- **ROUTE-LINK-BOUNDED.** Candidate-world merging uses the same limits before
  WORLD-ATOMIC-PUBLISH. Exhaustion leaves the previous world active.
- **ROUTE-RUNTIME-ADMITTED.** Ordinary runtime arm selection sees only route
  sets that have passed semantic well-formedness/admission. Selection itself
  has no “unknown because the checker budget ran out” branch.
- **ROUTE-BUDGET-NO-GUESS.** Budget exhaustion is neither subtype success nor
  subtype failure. Static/link admission reports complexity; it never invents
  a Boolean relation answer.
The existing ROUTE-SPLIT-LIMIT of 64 materialized atoms for one static call
remains a separate ceiling. Implementations may represent equivalent coverage
regions symbolically rather than eagerly constructing a Cartesian product.

## Type level

```telos
/// Compiler-derived: S's route set for Sel at G covers pack A (ROUTE-COVER). Route has
/// Arguments == A and Result == the ROUTE-RESULT type.
intrinsic trait Applies<Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>> {
  type Route |= CallShape
}

type RouteFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = <S as Applies<Sel, G, A>>::Route
type ResultFor<S, Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>>
  = RouteFor<S, Sel, G, A>::Result
```

- **ROUTE-ACCEPTS.** `Accepts<Sel, G>` still instantiates a selector. Its `Route` is now callable, with
  the bound `|= CallShape` only when one arm exists. So `RouteAt`, `ArgsAt`, `ResultAt`, `ArgsOf` and
  `ResultOf` are defined only for one-arm sets. On a multi-arm set, they don't reduce, and the checker
  directs the author to `RouteFor` and `ResultFor`.
- **ROUTE-P2.** `Applies` joins the intrinsic list. No other trait can state a shape for one call of an
  intersection, since `CallShape` requires one monomorphic shape.
- **ROUTE-CALL-KEY.** Keys gain the pack: `CallKey<S, Sel, G, A>`, well-formed when
  `S |= Applies<Sel, G, A>`. `Call<S>` gains `type Pack`, with `Arguments == Pack`, and its `Result` is
  that of `RouteFor`. On a one-arm route, `A` is that route's pack, and `CALL-KEY-UNIQUE` holds per
  `(S, Sel, G, A)`.
- **ROUTE-PERFORM.** Typed `perform` infers `A` from the static argument pack, so it's typed like the
  static send, including splits.
- **ROUTE-KEY-MATCH.** `match C::Sel` refines only `Sel`. `match C::Arguments { Pack<Expr> => … }` adds
  `C == CallKey<S, C::Sel, C::Generics, Pack<Expr>>`, which reduces `C::Result` to that route's result.
  CALL-MATCH-REFINES's `C::Generics == ()` equation requires a monomorphic set.

```telos
// OP-MIXED-GENERIC, restated.
scale<S>(_ k: S) -> Vector<ResultFor<T, #*(_), (), Pack<S>>>
  where T |= Applies<#*(_), (), Pack<S>>
```

## Families and methods

Families are sets of selectors, each with its route set. A `Method` is one arm.

- **ROUTE-FAM-SEND.** Activating a virtual family is the send, selection included. FAM-VIRTUAL and
  FAM-NO-SEARCH stand: a typed family still searches no patterns.
- **ROUTE-FAM-ACTIVATION.** `f(args)` is typed by `P |= Applies<sel, G, A>`, replacing `Accepts` in the
  activation table. Other activation kinds change in the same way.
- **ROUTE-SNAPSHOT.** A `MethodFamily` captures the owner's effective arms, per FAM-SNAPSHOT-EFFECTIVE.
  FAM-SNAPSHOT-FROZEN now means: activation never dispatches on the receiver's class, but it does select
  among frozen arms.
- **ROUTE-UNBOUND-FUNCTION.** A multi-arm single-entry `UnboundFamily` can be called directly,
  `f(x, args)`. It converts to a function type only where an expected callable type is a supertype of
  its route set, with the receiver first. With no expected type it stays an `UnboundFamily`.

  ```telos
  const all = Builder >> #add(_)               // MethodFamily, every arm
  xs.map(&Builder#add(_))                      // fine when map's expected function is covered
  let f = &Builder#add(_)                      // UnboundFamily; not a function value
  ```

- **ROUTE-METHOD-ARM.** A `Method` always denotes one implementation, typed by that arm's route
  `F` (MTH-ROUTE, [methods.md](methods.md)):

  ```telos
  native primitive class Method<H, Sel: Selector, F> where H |= Responds<Sel> { … }

  impl<C> Meta<C> {
    const method<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel)
      -> Method<C, Sel, ArmRoute<C, Sel, A>>
  }

  const one = Builder.method<Pack<Expr>>(#add(_))
  const area = Circle.method(#area)            // one arm: A is inferred
  ```

  - `A` selects the arm and must be exactly one arm's pack, or the reference is a compile error.
    It is a pack only at acquisition and is not a type parameter of `Method`.
  - On a one-arm selector `A` and `F` may be omitted, everywhere: `Method<Circle, #area>`
    elaborates to that arm's route (MTH-ELIDE).
  - MTH-EXACT-ENTRY and MTH-HOLDER-BOUND stand per arm. `holder` is the class declaring this arm, so
    arms of one set can have different holders.
  - `invokeOn` never selects, since its arguments are typed by `F`.
  - `MethodFamily#methodFor` and `DynamicMethod#typed` take `F` from the arm under the same rules.
- **ROUTE-BOUND-METHOD.** A `BoundMethodFamily` may select among its frozen arms. An exact `BoundMethod` retains one selected Method and never route-selects.

## Reflection

```telos
/// One arm of a surface entry.
intrinsic data RouteDescriptor(
  signature: CallableSignature,
  /// The declaration the arm comes from. `None` for protocol forms.
  origin: Option<TypeConstructor>,
)

intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  /// Non-empty, in canonical order. Replaces `signature` and `origin`.
  routes: PositionalPack<RouteDescriptor>,
  routable: Bool,
  isFinal: Bool,
)

intrinsic data TypeDescriptor {
  // Existing cases stand.
  /// A route set of two or more arms. One arm is always `Callable`.
  Routes(_ arms: PositionalPack<CallableSignature>)
  /// A meet, such as a meet arm's parameter `Expr & Stmt`. Two or more members, normalized.
  Intersection(_ members: PositionalPack<TypeDescriptor>)
}

impl MethodTable {
  /// All arms for a selector, in canonical order; empty when absent. Replaces Option<DynamicMethod>.
  native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>
  /// Selects after the route's generic type arguments are fixed.
  native resolve(_ selector: Selector, typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>)
    -> Option<DynamicMethod>
  /// Uses Dynamic-send generic inference, then performs fixed-G resolution.
  native resolveDynamic(_ selector: Selector, for arguments: PositionalPack<TypeDescriptor>)
    -> Option<MethodResolution>
}
```

- **ROUTE-CANONICAL.** Arms have one order: a linear extension of ROUTE-SPECIFIC, most specific first,
  with ties broken by the canonical semantic descriptor fingerprint of the normalized arm pack
  (DESC-FINGERPRINT-ORDERING, [descriptor-canonicalization.md](descriptor-canonicalization.md)).
  Source binder spelling, declaration order, display formatting and process-local IDs never matter
  (ROUTE-CANONICAL-NO-SOURCE).
- **ROUTE-DESC-ONE.** A one-arm route is never `Routes`, so REIFY-INTERNED has one form per type. A
  closure is always `Callable`.
- **ROUTE-DESC-ADMITTED.** A canonical `TypeDescriptor::Routes` or reflected
  multi-arm `SurfaceEntry.routes` is published only after the represented
  effective set passes ROUTE-ADMISSION-LIMIT. Reflection never manufactures an
  unadmitted executable set merely to answer a query (REIFY-ROUTES-ADMITTED).
- **ROUTE-DYNAMIC-METHOD.** A `DynamicMethod` is one arm. `MethodFamily#methods`, `MethodTable#entries`
  and `count` are per arm, and `effectiveMethods` omits shadowed arms.
- **ROUTE-HEAD-HIDDEN.** A head has no `Method`, `ImplementationKind`, attribute or reflective identity.
  `ImplementationKind` describes arms only.
- **ROUTE-INVOKE.** `DynamicMethod#invoke` runs its own arm, after its checks. It never selects.
- **ROUTE-VIEWER.** A protocol-typed arm is tested with the arm's declaring module as viewer. Its
  reflective signature is unaffected by the querying viewer.

Reflective resolution follows dispatch's phase order:

```text
fixed G:      table's effective arms → substitute G → test argument descriptors → select least admitting arm
Dynamic:      table's effective arms → DSP-DYNAMIC-GENERIC-INFER → fixed-G resolution
```

- **ROUTE-REFLECT-FIXED-G.** Fixed-G resolution substitutes the supplied route arguments before
  testing runtime argument descriptors.
- **ROUTE-REFLECT-DYNAMIC.** Dynamic reflective resolution uses the generic inference operation
  shared with Dynamic sends and returns the inferred `G` with the selected arm.
- **ROUTE-REFLECT-SAME-KERNEL.** Reflection does not implement an independent selection algorithm.
- **ROUTE-REFLECT-TABLE-SCOPE.** Resolution searches only the table's represented effective arms.

### Route-set miss diagnostics

- **ROUTE-DIAG-FIRST-SLOT.** If no arm admits a call, report the first argument slot where the
  viable arm frontier becomes empty.
- **ROUTE-DIAG-FRONTIER.** Start with all arms in the instantiated set. For each slot, retain only
  arms that admitted every preceding slot, then test the current slot. The first slot with no
  remaining arm is the failure site.
- **ROUTE-DIAG-EXPECTED-UNION.** At that slot, `expected` is the normalized union of substituted
  parameter types from arms viable before testing the slot. For `f(Int)` and `f(String)` called
  with `Bool`, the conceptual diagnostic is `expected: Int | String`, `actual: Bool`.
- **ROUTE-DIAG-SUBSTITUTED.** Expected types include receiver and route generic substitutions.
- **ROUTE-DIAG-ASSIGNED.** A failed setter or subscript assigned-value slot lowers to
  `TypeCheckSite::Assigned(selector)`, not an ordinary positional argument site.
- **ROUTE-DIAG-BOUNDED.** Explanations and candidate presentation are deterministic and bounded.
  Truncating candidate details does not change the exact semantic `expected`, `actual`, or site.

An internal value such as `RouteSelectionFailure { selector, failingSlot, actualType,
expectedTypes, viableArms }` may carry this information. It is diagnostic implementation data,
not a new public error hierarchy. Runtime lowering remains `TypeError` (see
[errors.md](errors.md)).

Future tests should verify that `f(Int)` and `f(String)` called with `Bool`
report `Int | String`, that a later slot is reported only after earlier slots
retain a viable arm, and that assigned-value misses use `Assigned`. They should
also compare `resolveDynamic` with Dynamic dispatch for generic and
non-generic sets, and confirm that omitted table arms are never discovered.


## Interception and forwarding

- **ROUTE-STUB-ENTRY.** A proxy has one stub per routable entry, not per arm.
  The stub preserves `Site = CallKey<S, sel, G, A>` from the initiating
  caller and forms `Arm = CallKey<S, sel, G, P>` from the exact selected
  declared arm pack `P`. They share selector and `G`, and
  `Arm::Result <: Site::Result`. A Dynamic arm miss raises `TypeError`
  before handler invocation.
- **ROUTE-CALLER-KEY-PRESERVED.** Arm selection never rewrites caller `Site`.
  Message reflection uses `Site`; interception arguments/proceed use `Arm`.
- **ROUTE-TARGET-RESELECTS.** `proceed` and `forward(to:)` are ordinary
  target sends, so target dispatch selects again and may choose a more-specific
  arm; ROUTE-MONOTONE preserves the `Arm::Result` bound.
- **ROUTE-FINAL-STUB.** Target-effective final behavior bypasses handlers even
  when the exposed protocol view omits finality.
- **ROUTE-MAP.** `MapResults` and `MapArguments` map each interceptable arm
  while preserving origin correspondence; mapped entries must remain
  ROUTE-UNAMBIGUOUS and ROUTE-MONOTONE.
- **ROUTE-REKEY.** `Rekey<Arm, T>` maps the selected source arm to its
  corresponding arm in `T`; it never replaces caller `Site`. For an
  unrelated compatible `T`, it is
  `CallKey<T, Arm::Sel, Arm::Generics, Arm::Pack>`.
- **ROUTE-TRANSFORM-KEYS.** `T` has one corresponding arm per source arm; a
  stub passes selected `Arm` and caller `Site` to the handler.
- **ROUTE-FORWARD.** `forward T to m` covers per arm. Declared arms replace
  their forwarded counterparts; remaining arms are proven sends to `m` and
  reselect on the target.

## Operators

- **OP-ROUTE-DECLINE.** In a bilateral probe frame, no admitting arm is a decline. This generalizes
  OP-PROBE-ENTRY.
- **OP-ROUTE-NO-FALLTHROUGH.** `unsupported()` in a chosen arm declines the whole direct route. Bilateral
  dispatch moves on to the reflected candidate, never to a less specific arm.
- **OP-ROUTE-REFLECTED.** Reflected selectors stay, because `Float` can't know a downstream `Complex`.
  They may be multi-arm, and OP-REFLECTED-SUB and OP-REFLECTED-CHECKED apply per arm.
- **OP-ROUTE-STATIC.** Static target selection refutes a direct route when no arm can admit the operand
  type. OP-STATIC-BOUND stands.
- **OP-CLOSED stands,** on one rationale: `T |= Add<T, Output = T>` burdens ordinary generic code. Core
  operator traits stay closed over `Self`.

```telos
data Complex<T>(re: T, im: T) {
  +(_ other: Complex<T>) -> Complex<T> { … }
  +(_ other: Quaternion<T>) -> Quaternion<T> { … }
  +(from other: T) -> Complex<T> { … }
}
```

### `Number`

```telos
native primitive class Number is Value {
  const native primitive +(_ other: Number) -> Number
}
native primitive class Int is Number {
  const native primitive +(_ other: Int) -> Int
  const native primitive +(_ other: Float) -> Float
  const native primitive +(_ other: Number) -> Number
}
native primitive class Float is Number {
  const native primitive +(_ other: Number) -> Float
}
impl Add for Int {}      // ROUTE-SUB: covered by the Int arm
impl Add for Float {}    // contravariance: Float <: Number
```

`-` and `*` take the same shape. `/`, `~/` and `**` keep the routes in
[core-traits.md](core-traits.md).

- **ROUTE-NUMBER-NO-ERASED.** With this shape, `erased` has no remaining use. WIT-INSTANCE, WIT-ERASED,
  WIT-SURFACE, WIT-ERASED-NO-SITE and FAM-ERASED-INSTANTIATE are withdrawn, and `erased` is removed.

### Equality

- **ROUTE-EQ.** `==(_: Point)` is a legal arm below the inherited `==(_: Any)`, added with `overload`.
  `==` is derived or root only if its effective set is exactly the root arm. Any other set counts as
  overriding `==` for DERIVE-EQ, DERIVE-HASH, DERIVE-IDENTITY and HASH-OVERRIDE-PAIR.

## Conversions

[conversions.md](conversions.md) owns `as` and `From<S>`.

```telos
impl From<Degrees> for Angle { Self.from(_ v: Degrees) -> Self { … } }
impl From<Radians> for Angle { Self.from(_ v: Radians) -> Self { … } }

let a = d as Angle         // uses ordinary route-set selection after static admission
let b = Angle.from(d)      // the same selection in the same dispatch world
```

- **CONV-SEND.** Each `From` application contributes one arm of `Self.from(_)` on the target's class side
  (ROUTE-IMPL-ARMS). `X.from(a)` is an ordinary multi-arm send to `Meta<X>`. This closes the "direct
  `X.from(a)`" item in conversions.md.
- **CONV-AS-STATIC-ADMISSION.** For static source type `S`, `T |= From<S>` proves that the conversion
  route set covers `S`.
- **CONV-AS-SEND.** After `as` selects user conversion under AS-ORDER, it uses ordinary route-set
  selection for `T.from(e)`.
- **CONV-AS-AGREE.** For the same value, target, and dispatch world, `e as T` and `T.from(e)` select
  the same arm. A runtime subtype may select a more-specific arm when static `From<S>` evidence proves
  coverage for `S` (CONV-RUNTIME-SPECIALIZE).
- **CONV-ORPHAN.** ROUTE-ORPHAN is the ownership rule for `impl From<S>`, at module level. This closes the
  package-ownership item in conversions.md.

## Cost

| Case | Behavior |
|---|---|
| One-arm selector | Unchanged, with no head or site change |
| Exact receiver and exact argument, or final set | Direct bind to the unique arm (compare FAM-DEVIRT) |
| Resolved-world build, no arm below the static argument type on any possible receiver class | Direct or per-class bind, with no arm test |
| `telos dev`, the REPL | Same optimized binding under WORLD-CACHE; a newly published world invalidates/deoptimizes an old-world binding |
| Other multi-arm send | Receiver inline cache, then a per-head decision tree on discriminating slots |
| Generic argument | Recover exact specialization metadata (REIFY-EXACT-RECOVERABLE); representation is category-specific |
| Dynamic send | World-guarded verdict records the arm only when exact receiver identity, fixed/inferred `G`, and the discriminating argument TypeIds fix it |

- **ROUTE-WORLD.** One route selection uses the effective set from the send's
  captured DispatchWorld.
- **ROUTE-CACHE-WORLD.** Cached route heads, decision trees and selected-arm
  verdicts are world-owned, world-keyed or world-guarded.
- **ROUTE-CACHE-ARG-TYPES.** A cached selected-arm verdict guards every
  runtime argument-type distinction on which that verdict depends; Dynamic
  generic inference also guards the observations that fixed `G`.
- **ROUTE-OPT-DISCRIMINATING.** A slot on which all candidate arms agree is never tested.
- **ROUTE-OPT-NO-ALLOC.** Selection allocates nothing on a hit. Decision trees are built lazily, and arm
  metadata is shared across classes.
- **ROUTE-BENCH.** Gate on `scripts/bench.sh vm` and the Wren comparisons, specifically `Int + Int`,
  `Int + Float`, megamorphic receivers and multi-arm sends.

## Amendments

Applied to the owning documents on 2026-11-06.

| Target | Change |
|---|---|
| [core-traits.md](core-traits.md) | "Numeric routes and generic witnesses" is replaced by [`Number`](#number). WIT rules and FAM-ERASED-INSTANTIATE are withdrawn. OP-CLOSED's rationale, OP-MIXED-GENERIC and the erased-route note change as above. |
| [surfaces.md](surfaces.md) | ROUTE-ENTRY, ROUTE-SUB and ROUTE-ACCEPTS. `Applies`, `RouteFor`, `ResultFor`. `CallKey` gains `A`; `Call` gains `Pack`. SURF-CONDITIONAL's coherence statement applies per arm. WIT-SURFACE leaves SURF-ROUTE-VARIANCE. |
| [typed-dispatch.md](typed-dispatch.md) | The "Selecting" send kind. DSP-OVERRIDE-VARIANCE applies through ROUTE-OVERRIDE-SUB, and its erased exception is removed. `G` is no longer empty because of erasure. `perform` per ROUTE-PERFORM. DSP-NEVER-CLASS-SIDE records COND-NEVER-CLASS. |
| [families.md](families.md) | ROUTE-FAM-ACTIVATION, ROUTE-SNAPSHOT, ROUTE-UNBOUND-FUNCTION. FAM-ERASED-INSTANTIATE removed. |
| [methods.md](methods.md) | ROUTE-METHOD-ARM, `lookup`, fixed-G `resolve`, Dynamic `resolveDynamic`, ROUTE-DYNAMIC-METHOD. Revised: MTH-ROUTE types a `Method` by its arm's route `F`, replacing the arm pack `A`. |
| [reflection.md](reflection.md) | `RouteDescriptor`, `SurfaceEntry.routes`. |
| [reified-types.md](reified-types.md) | `TypeDescriptor::Routes` and `Intersection`. REIFY-CALLABLE includes route sets for families. |
| [typed-interception.md](typed-interception.md) | `Invocation` uses the extended key. ROUTE-STUB-ENTRY replaces INT-STUB-PER-ROUTE. ROUTE-TRANSFORM-KEYS, ROUTE-REKEY and ROUTE-MAP. |
| [final-members.md](final-members.md) | ROUTE-FINAL-UNIFORM. |
| [conversions.md](conversions.md) | CONV-SEND and CONV-ORPHAN close two Open items. |
| README principles | `Applies` joins P2's list, and `erased` leaves the language. |
| `docs/specs` | None until adopted, as for all of buildwork. |

## Implementation

Land with step 7, typed dispatch, because route typing needs surfaces, reified types and override variance.

| Order | Work |
|---|---|
| 1 | Parse `overload` and accept arms. Add route sets to surface rows, with ROUTE-UNAMBIGUOUS, ROUTE-MONOTONE, ROUTE-SUB and disjointness in the shared subtype relation. |
| 2 | Send typing: ROUTE-COVER, ROUTE-RESULT, ROUTE-INFER-SYNTH, `Applies`. |
| 3 | Heads as real methods, with the plain type match as the first implementation. Add arm records to the artifact format and regenerate `artifacts/universe.telosc`. |
| 4 | Inheritance, impl arms, ROUTE-LINK-CHECK. |
| 5 | Move `Number` to route sets, adjust bilateral dispatch, and remove `erased` in the same change. |
| 6 | `From` arms on `Self.from(_)`, with static admission and route selection shared by `as` and direct sends. |
| 7 | With steps 8 and 9 of the proposal order: `Method` arm packs, reflection, stubs and surface maps. |
| 8 | Decision trees, caches and direct binding, each gated by ROUTE-BENCH. |

## To confirm

These come from static reading of the buildwork documents, and neither source nor tests were consulted. The
rules above stand either way. Each result affects only the implementation.

| Item | Why it matters |
|---|---|
| How duplicate selector declarations are rejected today | The rejection site becomes arm collection |
| Whether `overload` conflicts with an existing identifier or keyword | Contextual-keyword handling |
| How `impl` members enter runtime method tables today | ROUTE-GLOBAL-ARMS and head construction |
| Whether `Int` and `Float` primitive fast paths can honor shared native arms unchanged | ROUTE-NATIVE-SHARED and benchmarks |
| Which declared parameter types of `==` overrides exist in `packages/` | ROUTE-EQ migration |
| Declared variance of `List` and the other collections | Which applied arms are disjoint (ROUTE-APPLIED-MEET) |

## Invariants

| ID | Statement |
|---|---|
| WORLD-IMMUTABLE | published behavior snapshots are immutable |
| WORLD-ATOMIC-PUBLISH | validate a candidate before atomic publication; failure preserves the old world |
| WORLD-SEND-LATEST | each live send captures the latest world at its boundary |
| WORLD-ONE-SEND | one send uses one captured world for behavior-sensitive steps |
| WORLD-STATIC-COMPAT | reject updates that cannot preserve loaded static contracts |
| WORLD-GLOBAL-ARM | linked arms belong to the captured world |
| WORLD-METHOD-FROZEN | exact method handles retain their acquired implementations |
| WORLD-FAMILY-SNAPSHOT | exact family arms and implementations remain frozen |
| WORLD-FAMILY-LIVE | virtual family activation captures the latest world |
| WORLD-PROCEED-LIVE | each continuation or forward starts a live target send |
| WORLD-PROXY-SHAPE | proxy shape is fixed while target sends remain live |
| WORLD-CACHE | behavior-sensitive cache entries are world-safe |
| ROUTE-CONCEPTUAL | an arm is never a selector |
| ROUTE-ENTRY | one selector has one entry, whose route is an intersection of arms |
| ROUTE-RECEIVER-FIRST | exact receiver specialization and world fix the set before arguments matter |
| ROUTE-RUNTIME-SELECT | every send kind runs the least admitting arm by reified types |
| ROUTE-NO-USER-CODE | selection runs only membership tests |
| ROUTE-ARGUMENT-ORDER | arguments are evaluated once, left to right, before selection |
| ROUTE-NO-RESULT-SELECT | results and expected types never select |
| ROUTE-NO-CONVERSION | implicit conversions never take part in selection |
| ROUTE-SINGLE-UNCHANGED | one-arm selectors have no head and don't change |
| ROUTE-HEAD-LOWERING | a multi-arm entry is one real method with a compiler-owned type match |
| ROUTE-ARM-CODE | arms have no dictionary entries |
| ROUTE-HEAD-PER-CLASS | a class has a head only if its set differs from its superclass's |
| ROUTE-OPT-NOT-SEMANTICS | optimizations choose the arm the match would |
| ROUTE-LEAST | admitted arms always have one least element |
| ROUTE-SPECIFIC | specificity is pointwise pack subtyping |
| ROUTE-CONDITIONAL-GUARD | conditional arms need their `where` clause at the receiver's arguments |
| ROUTE-MISS-TYPEERROR | candidates that don't admit raise `TypeError` and never reach dNU; no candidate left is a selector miss |
| COND-ENTRY | a conditional member's entry holds `(guard, target)`; a single-arm one has a guard but no head |
| COND-DYNAMIC | a dynamic lookup evaluates the guard at the receiver's `TypeId`, and a false guard means absent |
| COND-PROVEN | proven sends carry a uniform contract and select the same exact-receiver entry as Dynamic sends |
| COND-MEMO | caches guard world, exact receiver and selector, plus argument types where needed |
| COND-RESPONDS | `respondsTo`, `understands` and `invoke` honor guards; reflection shows them |
| COND-NEVER-CLASS | a class-side send on a `Never`-reified parameter raises `TypeError` |
| ROUTE-UNAMBIGUOUS | arms are ordered, disjoint, or have a meet arm |
| ROUTE-MONOTONE | a more specific arm returns a subtype |
| ROUTE-TESTABLE | multi-arm parameter types are runtime-testable |
| ROUTE-NEEDS-SLOT | zero-slot selectors have one arm |
| ROUTE-REST-FIXED | rest slots never discriminate |
| ROUTE-NO-DEFAULTS | multi-arm parameters have no defaults |
| ROUTE-APPLIED-MEET | applied-type overlap follows declared variance |
| ROUTE-GENERIC-UNIFORM | arms share generic arity and bounds |
| ROUTE-RIGID | well-formedness holds at every instantiation |
| ROUTE-INSTANTIATE-FIRST | `G` is fixed before selection |
| ROUTE-G-NO-RESULT-INFER | expected result types never participate in multi-arm G inference |
| ROUTE-NO-G-SELECT | type arguments never discriminate |
| ROUTE-COVER | static arguments must be covered, with unions and sealed sums split |
| ROUTE-RESULT | the send's type is the union of least covering results |
| ROUTE-SPLIT-LIMIT | at most 64 atoms |
| ROUTE-DYNAMIC-ARGUMENT | a `Dynamic` argument takes all candidates and is checked by selection |
| ROUTE-INFER-SYNTH | arguments synthesize unless all arms agree; no backtracking |
| ROUTE-DYNAMIC | Dynamic entry uses fixed carried G when present, otherwise shared G inference, then least-arm selection |
| ROUTE-MESSAGE-UNCHANGED | Message preserves caller A/R; carried G fixes instantiation, while A never selects an arm |
| ROUTE-RESPONDS-SELECTOR | `respondsTo` and `understands` stay selector-level |
| ROUTE-SAME-BODY | same-body declarations are arms, unmarked |
| ROUTE-KINDS | only the listed member kinds may be multi-arm |
| ROUTE-LABELS-FIRST | a lint prefers labels for different operations |
| ROUTE-NATIVE-SHARED | native arms may share an implementation |
| ROUTE-ACCESS-UNIFORM | access is uniform across a set |
| ROUTE-FINAL-UNIFORM | `final` is uniform across a set |
| ROUTE-CONST-PER-ARM | `const` is per arm |
| ROUTE-METADATA-PER-ARM | attributes, kind and holder are per arm |
| ROUTE-OVERLOAD-MARK | `overload` is required exactly when at least one inherited arm survives alongside the declaration |
| ROUTE-SHADOW-RESOLVED | shadowed arms leave the set, and the rest is rechecked |
| ROUTE-SUPER | `super` selects from the superclass's set |
| ROUTE-OVERRIDE-SUB | a subclass set is a subtype of its superclass's set |
| ROUTE-IMPL-ARMS | each impl member contributes an arm |
| ROUTE-COHERENT | one pack has one explicit declaration per class |
| ROUTE-ORPHAN | adding an arm requires owning the trait, receiver or a type argument |
| ROUTE-LINK-CHECK | merged sets are rechecked at link or load |
| ROUTE-GLOBAL-ARMS | arms linked in the captured world are candidates subject to applicability; visibility narrows only proofs |
| ROUTE-MODULE-OWNED | module function sets never merge across modules |
| ROUTE-SUB | admitted set subtyping is per-arm coverage with atom splitting |
| ROUTE-TAIL | a subtype may have more arms in a known entry |
| ROUTE-OPTIONAL | presence applies to a whole entry |
| ROUTE-MERGE | `Merge` rejects non-equivalent sets |
| ROUTE-PROTOCOL-EQ | equivalent sets are one type |
| ROUTE-RELATION-BUDGET | route admission uses fixed deterministic semantic relation limits |
| ROUTE-ADMISSION-LIMIT | exhaustion rejects the candidate set rather than admitting an unknown relation |
| ROUTE-LINK-BOUNDED | link/load candidate worlds are budget-checked before publication |
| ROUTE-RUNTIME-ADMITTED | ordinary runtime selection sees only admitted route sets |
| ROUTE-BUDGET-NO-GUESS | budget exhaustion is neither true nor false for subtype/coherence |
| ROUTE-WORLD | one route selection uses one captured world's effective set |
| ROUTE-CACHE-WORLD | behavior-dependent route caches are world-safe |
| ROUTE-CACHE-ARG-TYPES | arm verdict caches guard all discriminating runtime argument types |
| ROUTE-ACCEPTS | `CallShape` projections exist only for one-arm sets |
| ROUTE-P2 | `Applies` is justified as a new intrinsic |
| ROUTE-CALL-KEY | keys are unique per `(S, Sel, G, A)` |
| ROUTE-PERFORM | `perform` types like the static send |
| ROUTE-KEY-MATCH | matching `C::Arguments` refines the key |
| ROUTE-FAM-SEND | activation is the send, selection included |
| ROUTE-FAM-ACTIVATION | activation is typed by `Applies` |
| ROUTE-SNAPSHOT | snapshots freeze arms and select among them |
| ROUTE-UNBOUND-FUNCTION | a multi-arm family becomes a function only at an expected supertype |
| ROUTE-METHOD-ARM | a `Method` is one arm, typed by that arm's route |
| ROUTE-BOUND-METHOD | only a bound family selects among frozen arms; an exact bound method never selects |
| ROUTE-CANONICAL | arm order is canonical and ignores source order |
| ROUTE-DESC-ONE | one arm is always `Callable` |
| ROUTE-DESC-ADMITTED | runtime/reflected route-set descriptors exist only for admitted effective sets |
| ROUTE-DYNAMIC-METHOD | a `DynamicMethod` is one arm |
| ROUTE-HEAD-HIDDEN | heads have no reflective identity |
| ROUTE-INVOKE | `DynamicMethod#invoke` never selects |
| ROUTE-VIEWER | protocol arms test with the declaring module as viewer |
| ROUTE-STUB-ENTRY | a proxy has one stub per entry and keys by arm |
| ROUTE-TARGET-RESELECTS | `proceed` and `forward` let the target select again |
| ROUTE-FINAL-STUB | a final set's stub bypasses the handler |
| ROUTE-MAP | a mapped entry must remain well-formed |
| ROUTE-REKEY | `Rekey` follows arm correspondence |
| ROUTE-TRANSFORM-KEYS | `T` has one corresponding arm per `S` arm |
| ROUTE-FORWARD | `forward` covers per arm |
| OP-ROUTE-DECLINE | no admitting arm in a probe frame declines |
| OP-ROUTE-NO-FALLTHROUGH | a decline never tries a less specific arm |
| OP-ROUTE-REFLECTED | reflected selectors stay, with per-arm rules |
| OP-ROUTE-STATIC | static target selection reads arms |
| ROUTE-NUMBER-NO-ERASED | `Number` uses route sets, and `erased` is removed |
| ROUTE-EQ | any non-root `==` set counts as overriding |
| CONV-SEND | each `From` application is an arm, and `X.from(a)` is a multi-arm send |
| CONV-AS-STATIC-ADMISSION | static `From<S>` proves route-set coverage for `S` |
| CONV-AS-SEND | `as` uses ordinary `Self.from(_)` route selection |
| CONV-AS-AGREE | `as` and direct `T.from(e)` select the same arm in one dispatch world |
| CONV-RUNTIME-SPECIALIZE | runtime subtypes may select a more-specific covered arm |
| CONV-ORPHAN | ROUTE-ORPHAN governs `impl From<S>` |
| ROUTE-CANONICAL-NO-SOURCE | route ordering ignores source spelling, source order, formatting, and local IDs |
| ROUTE-REFLECT-FIXED-G | reflective fixed-G selection substitutes G before testing arguments |
| ROUTE-REFLECT-DYNAMIC | reflective Dynamic resolution shares Dynamic generic inference |
| ROUTE-REFLECT-SAME-KERNEL | reflective resolution reuses the dispatch kernel |
| ROUTE-REFLECT-TABLE-SCOPE | resolution searches only represented table arms |
| ROUTE-DIAG-FIRST-SLOT | route misses identify the first slot where the viable frontier empties |
| ROUTE-DIAG-EXPECTED-UNION | runtime expected type is the normalized viable-arm union |
| ROUTE-DIAG-ASSIGNED | assigned-value misses use the Assigned error site |
| ROUTE-OPT-DISCRIMINATING | non-discriminating slots are never tested |
| ROUTE-OPT-NO-ALLOC | selection allocates nothing on a hit |
| ROUTE-BENCH | optimizations are gated on benchmarks |
