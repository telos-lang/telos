# Typed methods

Status: ratified within the future proposal, revised 2026-11-07. Closes G7 within the
proposal. Proposes replacing the untyped `Method`, `BoundMethod` and
`Behavior#methods` in `packages/universe/src/callable/method.telos` and
`object/behavior.telos`.

A `Method` is a reified concrete implementation. It is the exact, unbound,
single-entry corner of the family matrix ([families.md](families.md)), and it
also carries the reflective metadata of a declaration. A `Method` or `DynamicMethod`
retains its exact acquired implementation across later world publication
(WORLD-METHOD-FROZEN). Ordinary sends inside that implementation remain live.

## Typed `Method`

```telos
/// Concrete implementation selected for exact call selector `Sel`, typed
/// against receiver type `H`. The source declaration may be exact or
/// rest-capable; `declarationRoute` preserves that distinction.
/// `holder` is the class that declares the implementation.
/// MTH-HOLDER-BOUND: H <: holder. MTH-ROUTE: `F` is the captured arm's own route, as seen from
/// its holder. Contravariant in H, covariant in F.
/// One arm (ROUTE-METHOD-ARM). `F` may be omitted on a one-arm selector (MTH-ELIDE).
native primitive class Method<H, Sel: Selector, F> where H |= Understands<Sel> {
  const selector -> Selector { Sel }
  native declarationRoute -> DispatchRoute
  native holder -> TypeDescriptor
  /// Source declaration signature; rest-backed methods keep Rest descriptors here.
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native isFinal -> Bool
  native isConst -> Bool

  /// Exact-entry invocation (MTH-EXACT-ENTRY): runs this implementation and never dispatches.
  /// Never checks the receiver (MTH-HOLDER-BOUND).
  /// Typed by the captured arm, never by `H` (MTH-ROUTE).
  native invokeOn<G: PositionalPack<Type>>(
    _ receiver: H,
    ***arguments: Instantiated<Sel, F, G>::Arguments,
  ) -> Instantiated<Sel, F, G>::Result

  /// Never checks the receiver (MTH-HOLDER-BOUND).
  native bind(_ receiver: H) -> BoundMethod<H, Sel, F>

  /// Typed attribute query. A reified type test filters the declaration's attributes.
  native attributes<T>() -> PositionalPack<T>
}

/// How an implementation is provided. Replaces `implementationKind -> Symbol`
/// and the `isNative`/`isIntrinsic` flags.
intrinsic data ImplementationKind {
  Source
  Native
  Intrinsic
  Primitive
  ForwardStub(_ target: Selector)
  ProxyStub
  TraitProvided(_ trait: TypeConstructor)
}
```

`F` is a single arm's route: monomorphic, or generic with its own binders. It is
never a route set (ROUTE-DESC-ONE). `Instantiated` applies a type-argument pack `G` to it by
the same reduction `Accepts` performs, so it adds no intrinsic:

```telos
/// The route `F` of `Sel`, instantiated at `G`. Conforms to CallShape. Well-formed only when
/// `G`'s arity and bounds match `F`'s binders (the `Accepts` rule); `G` is `()` for a monomorphic arm.
type Instantiated<Sel: Selector, F, G: PositionalPack<Type>> = <OneEntry<Sel, F> as Accepts<Sel, G>>::Route

/// The route of the arm of `S`'s set for `Sel` whose pack is exactly `A`. Reduces by cases:
/// `RouteFor<S, Sel, (), A>` for a monomorphic arm, and `RouteOf<S, Sel>` for a one-arm selector
/// (which may be generic, with `A` omitted). Anything else is a compile error (ROUTE-METHOD-ARM).
type ArmRoute<S, Sel: Selector, A: CompletePack<Type>>
```

`OneEntry<Sel, F>` is the closed one-entry protocol form `{ Sel: F }`, the fragment of
SURF-PICK-EXACT-CLOSED. It is the only new row primitive ([surfaces.md](surfaces.md)).

Acquisition:

```telos
impl<C> Meta<C> {
  /// Effective implementation of `Sel` as seen from this class. The receiver must be
  /// a static class value, so the holder is C or an ancestor of C. `F` is the route of
  /// the arm that C's own set holds for `A`, which is the arm that runs.
  const method<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel)
    -> Method<C, Sel, ArmRoute<C, Sel, A>> where C |= Understands<Sel>
}

const area = Circle.method(#area)                // Method<Circle, #area, F>; F is Circle's arm; constant
let m = (Shape >> #render(...)).methodFor(#render(_))
```

- **MTH-ACQUISITION.** A typed `Method` is obtained only through
  `Meta<C>#method(_)` or `MethodFamily#methodFor(_)`. Both accept an exact
  selector proven by `Understands`; an exact miss may therefore resolve
  through a compatible rest declaration. `>>` never returns a `Method`
  (FAM-SPEC-UNIFORM). Runtime selectors go through `DynamicMethod`.

- **MTH-EXACT-ENTRY** (kept). `invokeOn` and bound activation run the
  implementation directly. They never re-dispatch, and so bypass any override
  in the receiver's class.
- **MTH-HOLDER-BOUND.** In `Method<H, Sel, F>`, `H` is always a subtype of
  `holder`. The implementation's body is typed for `holder`, so every
  `r: H` is a valid receiver, and `invokeOn` and `bind` never check.
  - Every acquisition path establishes the bound:
    - `Meta<C>#method(_)` on a static class: holder is `C` or an ancestor of it;
    - `MethodFamily#methodFor(_)`: `S <: owner <: holder` (FAM-OWNER-BOUND);
    - `DynamicMethod#typed<H, Sel, F>()`: checks `H <: holder` once, at conversion.
  - `Method` is contravariant in `H`, which preserves the bound.
  - The bound covers receivers only. It says nothing about results (MTH-ROUTE).
- **MTH-ROUTE.** `invokeOn` and `bind` are typed by `F`, the captured arm's own route, and
  never by what `H` would answer. The body that runs is the arm's, so narrowing `H` can't
  change its result type. `Method` is covariant in `F` by callable subtyping, since `F`
  appears only as a route.
  - Without this, `Shape#area -> Number` and `Circle#area -> Int` would let
    `Method<Shape, #area>` upcast to `Method<Circle, #area>`, claim `Int`, and run `Shape`'s body.
  - Every acquisition path takes `F` from the arm: `ArmRoute<C, …>` for `method(_)`, the
    owner's fragment `P` for `methodFor(_)` (never the narrowed `S`), and a checked
    conversion for `DynamicMethod`.
- **MTH-ELIDE.** On a one-arm selector `F` may be omitted. `Method<Circle, #area>` elaborates
  `F` from `Circle`'s effective arm. So `Method<Shape, #area>` doesn't convert to it when
  `Circle` narrows the result, which is the correct rejection. Naming `F` in a multi-arm
  selector's generic arm is deferred (see Deferred).
- **MTH-GENERIC.** A generic implementation is instantiated per invocation:
  `G` is inferred, and `Instantiated<Sel, F, G>` must be well-formed, as for a send.
- **MTH-TYPED-ATTRIBUTES.** `attributes<A>()` replaces the `Dynamic`
  `attributes` and `attributesOfType(_)`. `Behavior` gets the same member.
  Attributes are also how members are discovered, as patterns can't select by
  name prefix (SEL-BASE-EXACT):

  ```telos
  let tests = Suite.effectiveMethods.entries.filter(|m| not m.attributes<Test>().isEmpty)
  ```
- **MTH-REFLECT-ONLY-METADATA.** A `Method` exposes descriptors and
  attributes, not its bytecode or its captured environment. Bytecode
  inspection is tooling authority.

## Exact bound methods

`BoundMethod<H, Sel, F>` stores the receiver, the exact Method/arm identity and any required captured environment. `F` is the complete selected arm route, including its argument pack `A`; neither `A` nor the result is widened to a selector family. Activation instantiates that Method's generic arguments, checks against its exact route and invokes its captured implementation. It performs no selector lookup, subclass redispatch or route selection (MTH-BIND-EXACT, MTH-BOUND-EXACT-ENTRY, MTH-BOUND-A). It is one Callable in reflection. Publication cannot replace the captured Method (MTH-BOUND-WORLD). `MethodFamily.bind` instead returns `BoundMethodFamily`, which may select among frozen arms (MTH-BOUND-FAMILY-SEPARATE).

## Checked handle: `DynamicMethod`

Some selectors are only known at runtime: methods listed from a `MethodTable`
or a snapshot, or a method looked up by a runtime `Selector`. These are
`DynamicMethod`s.

```telos
native primitive class DynamicMethod {
  /// Declaration route. Rest declarations appear once in a MethodTable.
  native route -> DispatchRoute
  /// Present only for exact declarations.
  const selector -> Option<Selector> { route.exact }
  native holder -> TypeDescriptor
  /// Source declaration signature, including Rest descriptors.
  native signature -> CallableSignature
  native kind -> ImplementationKind
  /// True when this arm is a conditional member whose guard is evaluated per receiver `TypeId` (COND-ENTRY).
  native isConditional -> Bool
  native attributes<A>() -> PositionalPack<A>
  /// Checked conversion: succeeds when H <: holder, route.accepts(Sel), and
  /// the route specialized at exact Sel has signature <: F (MTH-ROUTE).
  native typed<H, Sel: Selector, F>() -> Result<Method<H, Sel, F>, TypeError> where H |= Understands<Sel>
  /// Erased exact invocation, checked like a Dynamic send: holder check, entry check, result check.
  /// AnyMessage is the case A = Pack<***: Any>, R = Any.
  native invoke<A: CompletePack<Type>, R>(_ message: Message<A, R>, on receiver: Any) -> R
}

/// Declared implementations of one behavior: its own declarations, not inherited ones.
intrinsic data MethodTable internal(entries: PositionalPack<DynamicMethod>)

/// Result of resolving a Dynamic generic route. `typeArguments` is the exact G
/// used for selection and invocation.
intrinsic data MethodResolution(
  /// Exact selector that was resolved, even when method.route is RestMethod.
  selector: Selector,
  method: DynamicMethod,
  typeArguments: PositionalPack<TypeDescriptor>,
)

impl MethodTable {
  /// Exact declared arms only, in canonical order; rest declarations are not returned.
  native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>
  /// Exact lookup first, then compatible rest declaration; route selection
  /// occurs after the generic instantiation is already fixed.
  native resolve(
    _ selector: Selector,
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  )
    -> Option<DynamicMethod>
  /// The same generic inference and selection path as a Dynamic send.
  native resolveDynamic(_ selector: Selector, for arguments: PositionalPack<TypeDescriptor>)
    -> Option<MethodResolution>
  const count -> Int { entries.count }
}
```

`entries` contains each declaration once, including each rest declaration
once. `lookup` is exact-only. `resolve` and `resolveDynamic` first use
exact arms and only after a complete exact miss consider compatible rest
declarations in dispatch precedence order. A selected rest declaration is
specialized to the requested exact selector shape before ordinary
generic/route-arm selection. Neither operation discovers inaccessible,
conditional, unloaded, or otherwise absent declarations independently of the
table.

For a generic arm:

```telos
class C {
  f<T>(_ x: T) -> T { x }
}

let result = C.effectiveMethods.resolveDynamic(#f(_), for: Pack<Int>)
// result.method is C.f; result.typeArguments is Pack<Int>.
```

`resolveDynamic` uses the same `G` inference and arm selection as a Dynamic
send. Future tests should compare reflective resolution with dispatch for
monomorphic and generic route sets, including a table that omits an otherwise
visible arm.

- `Behavior#methods -> MethodTable` lists declared implementations.
  `Behavior#effectiveMethods -> MethodTable` adds inherited, trait-provided
  and forwarded ones, as seen from that behavior.
- **MTH-DYNAMIC-CHECKED.** `DynamicMethod#invoke` checks receiver <: holder
  on every call, evaluates the arm's guard at the receiver's `TypeId` when it is conditional
  (COND-RESPONDS), then applies DSP-DYNAMIC-ENTRY-CHECKED and
  DSP-RESULT-EXPECTS. Typed code obtains a
  `Method` only through `typed<H, Sel, F>()`.

## Deferred

- A statically typed `Method<H, Sel, F>` still needs a type-level binder form
  to name an arbitrary generic arm of a multi-arm selector. Runtime reflection
  is defined: `resolveDynamic` returns both the selected arm and the inferred
  type-argument pack.

## Invariants

| ID | Statement |
|---|---|
| MTH-EXACT-ENTRY | exact invocation never dispatches |
| MTH-DECL-ROUTE | Method.selector is the exact call selector; declarationRoute records whether its source declaration was exact or rest-capable |
| MTH-REST-ONCE | DynamicMethod/MethodTable represent one rest declaration once rather than expanding accepted selectors |
| MTH-ACQUISITION | typed methods come from `method(_)` or `methodFor(_)`, never from `>>` |
| MTH-HOLDER-BOUND | `H <: holder` in `Method<H, Sel, F>`; established at acquisition, so invocation never checks; contravariant in `H` |
| MTH-ROUTE | a method is typed by its captured arm's route `F`, never by `H`; covariant in `F` |
| MTH-ELIDE | `F` may be omitted on a one-arm selector and elaborates from the holder's effective arm |
| MTH-GENERIC | generic implementations are instantiated per invocation and checked like a send |
| MTH-TYPED-ATTRIBUTES | attribute queries are typed by reified type tests |
| MTH-REFLECT-ONLY-METADATA | methods expose metadata, not bytecode or environment |
| MTH-DYNAMIC-CHECKED | `DynamicMethod` invocation is fully checked; typed access goes through `typed<H, Sel, F>()`, which checks the holder and the arm signature |
| MTH-RESOLVE-FIXED-G | `resolve(sel, G, args)` selects after substituting supplied `G` |
| MTH-RESOLVE-DYNAMIC | `resolveDynamic(sel, args)` runs Dynamic generic inference, then fixed-`G` resolution |
| MTH-RESOLVE-SAME-KERNEL | reflective resolution reuses dispatch inference and selection |
| MTH-RESOLUTION-CARRIES-G | a resolved generic method exposes the exact `G` used for its route |
| MTH-TABLE-SCOPE | resolution searches only arms represented by the table |
