# Typed methods

Status: ratified within the future proposal on 2026-11-04. Closes G7 within the
proposal. Proposes replacing the untyped `Method`, `BoundMethod` and
`Behavior#methods` in `packages/universe/src/callable/method.telos` and
`object/behavior.telos`.

A `Method` is a reified concrete implementation. It is the exact, unbound,
single-entry corner of the family matrix ([families.md](families.md)), and it
also carries the reflective metadata of a declaration.

## Typed `Method`

```telos
/// Concrete implementation of selector `Sel`, typed against receiver type `H`.
/// `holder` is the class that declares the implementation.
/// MTH-HOLDER-BOUND: H <: holder. Contravariant in H.
/// One arm (ROUTE-METHOD-ARM). `A` is that arm's exact pack, and may be omitted on a one-arm selector.
native primitive class Method<H, Sel: Selector, A: CompletePack<Type>> where H |= Responds<Sel> {
  const selector -> Selector { Sel }
  native holder -> TypeDescriptor
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native isFinal -> Bool
  native isConst -> Bool

  /// Exact-entry invocation (MTH-EXACT-ENTRY): runs this implementation and never dispatches.
  /// Never checks the receiver (MTH-HOLDER-BOUND).
  native invokeOn<G: PositionalPack<Type>>(_ receiver: H, ***arguments: A)
    -> ResultFor<H, Sel, G, A>
    where H |= Applies<Sel, G, A>

  /// Never checks the receiver (MTH-HOLDER-BOUND).
  native bind(_ receiver: H) -> BoundMethod<H, Sel>

  /// Typed attribute query. A reified type test filters the declaration's attributes.
  native attributes<A>() -> PositionalPack<A>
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

Acquisition:

```telos
impl<C> Meta<C> {
  /// Effective implementation of `Sel` as seen from this class. The receiver must be
  /// a static class value, so the holder is C or an ancestor of C.
  const method<A: CompletePack<Type>, Sel: Selector>(_ selector: Sel) -> Method<C, Sel, A> where C |= Responds<Sel>
}

const area = Circle.method(#area)                // Method<Circle, #area>; constant
let m = (Shape >> #render(...)).methodFor(#render(_))
```

- **MTH-ACQUISITION.** A typed `Method` is obtained only through
  `Meta<C>#method(_:)` or `MethodFamily#methodFor(_:)`. `>>` never returns a
  `Method` (FAM-SPEC-UNIFORM). Runtime selectors go through `DynamicMethod`.

- **MTH-EXACT-ENTRY** (kept). `invokeOn` and bound activation run the
  implementation directly. They never re-dispatch, and so bypass any override
  in the receiver's class.
- **MTH-HOLDER-BOUND.** In `Method<H, Sel>`, `H` is always a subtype of
  `holder`. The implementation's body is typed for `holder`, so every
  `r: H` is a valid receiver, and `invokeOn` and `bind` never check.
  - Every acquisition path establishes the bound:
    - `Meta<C>#method(_:)` on a static class: holder is `C` or an ancestor of it;
    - `MethodFamily#methodFor(_:)`: `S <: owner <: holder` (FAM-OWNER-BOUND);
    - `DynamicMethod#typed<H, Sel>()`: checks `H <: holder` once, at conversion.
  - `Method` is contravariant in `H`, which preserves the bound.
- **MTH-GENERIC.** A generic implementation is instantiated per invocation:
  `G` is inferred, and `H |= Applies<Sel, G, A>` is checked as for a send.
- **MTH-TYPED-ATTRIBUTES.** `attributes<A>()` replaces the `Dynamic`
  `attributes` and `attributesOfType(_:)`. `Behavior` gets the same member.
  Attributes are also how members are discovered, as patterns can't select by
  name prefix (SEL-BASE-EXACT):

  ```telos
  let tests = Suite.effectiveMethods.entries.filter(|m| not m.attributes<Test>().isEmpty)
  ```
- **MTH-REFLECT-ONLY-METADATA.** A `Method` exposes descriptors and
  attributes, not its bytecode or its captured environment. Bytecode
  inspection is tooling authority.

## Checked handle: `DynamicMethod`

Some selectors are only known at runtime: methods listed from a `MethodTable`
or a snapshot, or a method looked up by a runtime `Selector`. These are
`DynamicMethod`s.

```telos
native primitive class DynamicMethod {
  native selector -> Selector
  native holder -> TypeDescriptor
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native attributes<A>() -> PositionalPack<A>
  /// Checked conversion: succeeds when H <: holder and Sel equals `selector` (MTH-HOLDER-BOUND).
  native typed<H, Sel: Selector, A: CompletePack<Type>>() -> Result<Method<H, Sel, A>, TypeError> where H |= Responds<Sel>
  /// Erased exact invocation, checked like a Dynamic send: holder check, entry check, result check.
  /// AnyMessage is the case A = Pack<***: Any>, R = Any.
  native invoke<A: CompletePack<Type>, R>(_ message: Message<A, R>, on receiver: Any) -> R
}

/// Declared implementations of one behavior: its own declarations, not inherited ones.
intrinsic data MethodTable internal(entries: PositionalPack<DynamicMethod>)

impl MethodTable {
  /// All arms for a selector, in canonical order; empty when absent.
  native lookup(_ selector: Selector) -> PositionalPack<DynamicMethod>
  /// The arm a send with these reified argument types would run.
  native resolve(_ selector: Selector, for arguments: PositionalPack<TypeDescriptor>)
    -> Option<DynamicMethod>
  const count -> Int { entries.count }
}
```

- `Behavior#methods -> MethodTable` lists declared implementations.
  `Behavior#effectiveMethods -> MethodTable` adds inherited, trait-provided
  and forwarded ones, as seen from that behavior.
- **MTH-DYNAMIC-CHECKED.** `DynamicMethod#invoke` checks receiver <: holder
  on every call, then applies DSP-DYNAMIC-ENTRY-CHECKED and
  DSP-RESULT-EXPECTS. Typed code obtains a
  `Method` only through `typed<H, Sel>()`.

## Invariants

| ID | Statement |
|---|---|
| MTH-EXACT-ENTRY | exact invocation never dispatches |
| MTH-ACQUISITION | typed methods come from `method(_:)` or `methodFor(_:)`, never from `>>` |
| MTH-HOLDER-BOUND | `H <: holder` in `Method<H, Sel>`; established at acquisition, so invocation never checks; contravariant in `H` |
| MTH-GENERIC | generic implementations are instantiated per invocation and checked like a send |
| MTH-TYPED-ATTRIBUTES | attribute queries are typed by reified type tests |
| MTH-REFLECT-ONLY-METADATA | methods expose metadata, not bytecode or environment |
| MTH-DYNAMIC-CHECKED | `DynamicMethod` invocation is fully checked; typed access goes through `typed<H, Sel>()` |
