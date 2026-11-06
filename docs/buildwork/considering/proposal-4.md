# Typed surfaces, interception, reflection and errors: the consolidated design

## 0. Basis

**Ratified, and used as fixed inputs below:**

- supertraits written `trait NetworkError |= Error`;
- dispatchable existentials written `any Tr`;
- combined conformance blocks written `impl A + B for C`.

**Constraints from the research that decide much of the design:**

1. **`DSP-DNU-ONLY-ON-MISS`.** dNU is never a routing mechanism.
2. **`DSP-ACCESS-NOT-MISS`.** An inaccessible method is an access violation, not a miss.
3. **`DSP-EXACT-BEFORE-REST`.** Exact lookup across the whole hierarchy happens before any rest-capable lookup.
4. **`FAM-BOUND-LOOKUP-LIVE`.** A family is a live routing capability.
5. **`MTH-EXACT-ENTRY`.** `invokeOn` never re-dispatches.
6. **`SEL-STRUCTURAL-IDENTITY`, `SEL-SLOT-ORDER`, `SEL-SETTER-VALUE-EXTERNAL`.** Selector identity is base + kind + ordered slots, positional before labeled, and the setter's value is not a slot.
7. **`Dynamic` is `Boundary::Dynamic`, never a `Type`** (`type-level-domains.md`). So reflection objects must use `Any`, not `Dynamic`, in their component types.
8. **ADR-0036: no default arguments.**
9. **Traits are nominal, with explicit conformance.**
10. **C4 compiler-derived sealed capabilities** (`Product`, `OrderedProduct`) give the precedent for associated-type projections the compiler derives itself.
11. **`intrinsic data Kind { Type, Arrow, Row(_ field: Type), Bound }`** and `RecordRowData { fields, tail }` with `RecordRowField.key: FieldKey`.

**The organizing idea, sharpened as you asked:**

- A type's behavior is not a free-standing operator such as `SurfaceOf<T>`. It is an **associated type** of a compiler-derived capability: `T::Surface`.
- Selector membership is not a Boolean, and not a misuse of `:`. It is a **compiler-derived conformance** `S |= Responds<Sel>` whose associated type `Route` carries the call shape.
- Argument and result types are **projections**: `<S as Responds<Sel>>::Route::Arguments`.
- Every library operator is then a **transparent alias with a definition**. Only the minimal row-level primitives are `intrinsic`.

## 1. Evaluation of the attached proposal

The attached design agrees with this one on the core idea, behavior as selector-keyed rows, and contributes several good invariants. But some of its mechanisms break ratified constraints, and some of its syntax is not Telos syntax.

### 1.1 Adopted as is

|Item|Note|
|---|---|
|Behavioral surfaces as selector-keyed rows that reuse the row machinery|the shared core idea|
|`SURF-WIDTH-SUB`, `SURF-ROUTE-VARIANCE`, `PROT-STRUCTURAL-EQ`|kept as invariant IDs (§13)|
|Protocols purely structural (its Q1 option A)|named protocols are aliases|
|`Interceptor` as an ordinary trait (its Q2 option A)|no interception syntax|
|Implicit lifting of selector literals in type position (its Q3 option A)|already supported by `TypeData::Exact(StaticValueId)`; no new type form|
|Surface operators are structural row operations, not a general type-level lambda calculus|each operator is a filter or map over a finite normalized row|
|Phased migration of errors (its Q5 option A)|§11.6|

### 1.2 Adopted with changes

|Attached|Changed to|Reason|
|---|---|---|
|`intrinsic type SurfaceOf<T>`|associated type `T::Surface` on the derived capability `Behavioral`; `SurfaceOf<T>` kept as an alias|matches the C4 derived-capability pattern; gives a projection, not an operator|
|`Sel: SelectorIn<Surface>`|`S \|= Responds<Sel>` (and `Understands<Sel>`)|`:` means domain classification, and conformance applies to _types_, not static values. The conformance's evidence carries `Route` as an associated type.|
|`Has<S, Sel>: Bool`|the conformance above|a `Bool` can't sit in a `where` clause or carry the route|
|`data Route<Args, Result>` phantom marker|entries are **callable types**; projections come through the derived capability `CallShape`|no new type former. The selector already encodes getter, setter or method.|
|`Kind::Row(Route<…>)` "with no change to the kind system"|new kind `Kind::SelectorRow(_ route: Type)`|`Row` is keyed by `FieldKey`, so selector keys need their own row kind. `DOM-NO-SUBKIND` forbids pretending otherwise.|
|`forwards S to expr` as a **dNU desugaring**|`forward T to member` generating **real stub methods**|the attached version violates `DSP-DNU-ONLY-ON-MISS`|
|`proceed` with "chain semantics" (its Q4)|`proceed` sends to the wrapped target. Stacked proxies compose because the target can itself be a proxy.|no chain machinery needed|
|`SURF-PROJECT-FAITHFUL` ("public interface")|`SURF-ACCESS-RELATIVE`|`DSP-ACCESS-NOT-MISS` and the `TypingContext` authorities make surfaces relative to the viewer|

### 1.3 Rejected

|Attached|Reason|
|---|---|
|A "typed dNU check" step added to dispatch; `DNU-TYPED-RESIDUAL`|adds a dispatch phase and turns dNU into routing. It breaks `DSP-DNU-ONLY-ON-MISS` and the `DoesNotUnderstandBoundary` effect boundary.|
|`Message<Surface, Sel>` typed for dNU|dNU is miss-only and untyped. Typed traffic is `Invocation`.|
|"Protocol is a _closed_ surface" together with width subtyping|contradicts record law "closed targets reject surplus". Protocols must be open (§5.2).|
|`ReadonlyProxy`: "no runtime check needed"|`perform` and reified downcasts bypass a static view. Enforcement needs `Capability.attenuate` (§7.4).|
|`class Proxy<S> is Interceptor<S>`|`is` is superclass syntax; conformance is `impl`.|
|`conform X is Error`|not Telos syntax: `impl Error for X`.|
|`cause: Error? = nil`|ADR-0036 forbids default arguments, a trait isn't a type (needs `any`), and absence is `Option`.|
|`data Result<T, E> where E is Error`|over-constrains `Result` (§11.5)|
|Exhaustive matching over a trait's "sealed conformance set"|traits are open. Exhaustiveness belongs to `data` sums.|
|`Map<Selector, Dynamic>` in examples|`Dynamic` is not a type. Use `Any`.|
|`target.perform(…)` inside typed interceptors|erases types. Use `invocation.proceed()` or `invocation.forward(to:)`.|
|Two `Optional<S>` members of different arity|ambiguous type-member overloading. Use `Optional<P>` and `AllOptional`.|

## 2. Layers

```text
L0  Kinds & type forms        Kind::SelectorRow, TypeData::Surface(row), Exact(selector)
L1  Selector data             Selector, SelectorPattern, SelectorBase/Kind/Slot (intrinsic data)
L2  Call shapes               intrinsic trait CallShape { Arguments, Result }      (callable types)
L3  Surfaces                  intrinsic trait Behavioral { Surface }                (all behavior types)
                              intrinsic trait Protocol { Lookup, Resolve, Pick, … } (protocol forms)
                              intrinsic trait Responds<Sel>/Understands<Sel> { Route }
                              library aliases: ArgsOf, ResultOf, Pick, Omit, Readonly, Async, …
L4  Messages & invocations    data Message (erased), data Invocation<S, Sel> (typed), Proceed<S, Sel>
L5  Routing                   `forward T to m` (compile-time stubs), Proxy.of (synthesized classes),
                              Interceptor<S>, Capability.attenuate, typed Family<P>
L6  Reflection boundary       TypingContext.surface, SurfaceDescriptor, typed Behavior
L7  Errors                    trait Error, supertraits, any Error, data errors, Result, Raise
```

Each layer depends only on the layers above it in this list. dNU appears only in L4, as the consumer of an erased `Message`, and is never on a typed path.

## 3. L0: kinds and type forms

### 3.1 Kind language

```telos
// type-level-domains.md — amended
intrinsic data Kind {
  Type
  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)
  Row(_ field: Type)                // FieldKey-keyed rows (records) — unchanged
  SelectorRow(_ route: Type)        // NEW: Selector-keyed rows (surfaces); route ⦂ callable types
  Bound(_ level: Int)
}
```

`SelectorRow` is a **separate kind**, not a refinement of `Row`, so `DOM-NO-SUBKIND` holds. The implementation still shares the row algebra: `RecordRowData` becomes generic over the key, and `row_solver.rs` is reused for lack constraints, tail unification and zonking.

```rust
// telos-semantic/src/types/row.rs — sketch
pub struct RowField<K, T = TypeId> { pub key: K, pub ty: T, pub presence: StructuralMemberPresence }
pub struct RowData<K> { pub fields: Box<[RowField<K>]>, pub tail: RecordRowTail }
pub type RecordRowData  = RowData<FieldKey>;      // existing alias, existing behavior
pub type SurfaceRowData = RowData<SelectorId>;    // canonical order = selector canonical order
```

```rust
// telos-semantic/src/types/store.rs — new TypeData arm
TypeData::Surface(SurfaceRowId)   // protocol type form; parallel to TypeData::Record(RecordRowId)
```

The record-row laws T0700–T0721 are restated **parametrically over the key domain**, with one extra law for the selector domain: `SurfaceRowEntryCallable`, meaning every entry's type is a callable type.

### 3.2 Selector singletons

A selector literal in type position, `Responds<#render(_, debug)>`, elaborates to `Exact(sel)`, which `TypeData::Exact(StaticValueId)` already supports. A static value parameter `<Sel: Selector>` is a static parameter of sort `Selector`, the convention already settled. Inside a body, `Sel` is a value of type `Selector`. In types, it's the singleton.

## 4. L1: selectors as data

```telos
// packages/universe/src/reflection/selector.telos — replaces the native classes

/// Base of a selector: a named member or the subscript base.
intrinsic data SelectorBase {
  Named(_ name: Symbol)
  Subscript
}

/// The five exact selector kinds (selectors.md §kinds).
intrinsic data SelectorKind {
  Getter
  Setter
  Method
  SubscriptGet
  SubscriptSet
}

/// One structural slot. Positional slots precede labeled slots (SEL-SLOT-ORDER).
intrinsic data SelectorSlot {
  Positional
  Label(_ name: Symbol)
}

/// Exact selector identity: base + kind + ordered slots (SEL-STRUCTURAL-IDENTITY).
/// A setter's assigned value is not a slot (SEL-SETTER-VALUE-EXTERNAL).
/// Constructor is internal: values come from literals, `parse`, or `make`, which
/// enforce slot order and kind/base compatibility.
intrinsic data Selector internal(
  base: SelectorBase,
  kind: SelectorKind,
  slots: PositionalPack<SelectorSlot>,
)

impl Selector {
  /// Canonical text (`render(_,debug)`, `name=(_)`, `[_]=(_)`); inverse of `parse`.
  native toString -> String
  native Self.parse(_ text: String) -> Result<Selector, SelectorSyntaxError>
  native Self.make(
    base: SelectorBase,
    kind: SelectorKind,
    slots: PositionalPack<SelectorSlot>,
  ) -> Result<Selector, SelectorFormationError>
  const arity -> Int { slots.count }
}

/// Base matcher for patterns.
intrinsic data BasePattern {
  Exact(_ base: SelectorBase)
  Any
}

/// Slot matcher: exact slots, or a fixed prefix followed by the `...` gap.
intrinsic data SlotPattern {
  Exact(_ slots: PositionalPack<SelectorSlot>)
  Prefix(_ slots: PositionalPack<SelectorSlot>)    // `render(_, ...)`
  Any                                              // `render(...)`
}

/// Predicate over exact selectors. Source forms: `render(...)`, `render...`,
/// `value=`, `[...]=`. Kind-only forms are provided as constants below.
intrinsic data SelectorPattern internal(
  base: BasePattern,
  kinds: PositionalPack<SelectorKind>,     // non-empty; `render...` = all kinds of base `render`
  slots: SlotPattern,
)

impl SelectorPattern {
  const matches(_ selector: Selector) -> Bool {
    base.admits(selector.base) && kinds.contains(selector.kind) && slots.admits(selector.slots)
  }
  native Self.parse(_ text: String) -> Result<SelectorPattern, SelectorSyntaxError>

  const Self.setters -> SelectorPattern {
    SelectorPattern(BasePattern::Any, kinds: (SelectorKind::Setter,), slots: SlotPattern::Any)
  }
  const Self.subscriptSetters -> SelectorPattern {
    SelectorPattern(BasePattern::Any, kinds: (SelectorKind::SubscriptSet,), slots: SlotPattern::Any)
  }
  const Self.everything -> SelectorPattern { … }
}
```

- **Runtime representation** is unchanged. Method dictionaries and inline caches still key on interned `Symbol`s. A `Selector` value is decoded only when it's reflected, and `telos-common::Selector` stays the single encoder. The surface `data` is its exact image: `encode ∘ decode = id`.
- **Equality and hashing** are derived from `data`. The native `==(_ other: Dynamic)` and `hash` go away.
- **Static use.** `Selector` and `SelectorPattern` are structural static data, so they're usable as `<Sel: Selector>` and `<P: SelectorPattern>`. `matches` is `const`, so the type-level `Pick` and `Omit` can call it.
- **The kind-only constants** (`setters`, `subscriptSetters`) fill a gap: source patterns can't currently express "any setter".

## 5. L2–L3: call shapes and surfaces

### 5.1 Call shapes

```telos
// packages/universe/src/reflection/surface.telos

/// Compiler-derived for every callable type `(…) -> R`, including generic and
/// rest-capable callable types. No user conformances.
intrinsic trait CallShape {
  type Arguments: CompletePack<Type>     // both lanes, ARG-COMPLETE-SHAPE-PRESERVED
  type Result
}
```

The route for each selector kind:

| Selector kind              | Route type                         | `Arguments`                                                           |
| -------------------------- | ---------------------------------- | --------------------------------------------------------------------- |
| Getter `name`              | `() -> String`                     | `Pack<>`                                                              |
| Setter `name=(_)`          | `(String) -> Unit`                 | `Pack<String>` (the assigned value is an argument, though not a slot) |
| Method `render(_, debug)`  | `(Document, debug: Bool) -> Image` | `Pack<Document, debug: Bool>`                                         |
| SubscriptGet `[_]`         | `(Int) -> T`                       | `Pack<Int>`                                                           |
| SubscriptSet `[_]=(_)`     | `(Int, T) -> Unit`                 | `Pack<Int, T>`                                                        |
| Generic method `map<U>(_)` | `<U>((T) -> U) -> List<U>`         | projection stays polymorphic until `U` is instantiated                |
| Rest-capable `sum(*)`      | `(*Int) -> Int`                    | `Pack<*: Int>`                                                        |

Route attributes such as `const` belong to the callable type and follow the covariance rule already settled.

### 5.2 Protocol syntax and openness

```telos
protocol Renderer {
  render(_ doc: Document, debug: Bool) -> Image
  const name -> String
}

protocol MaybeFlush {
  flush()? -> Unit
}

// Anonymous protocol type, usable anywhere a type is expected:
let sink: protocol { flush() -> Unit } = …

// Captured surface row variable (Kind::SelectorRow), mirroring records' `**R`:
logged<**R>(_ x: protocol { name -> String, **R }) -> protocol { name -> String, **R }

// Closed surface:
exact protocol Pair { first -> Int; second -> Int }
```

**Protocol forms are open by default**: an implicit `...` tail. A protocol is a _lower bound_ on behavior, and width subtyping then follows from the existing open-tail law with no protocol-specific rule. Records stay closed by default: the two forms answer different questions (a value's shape versus a set of required behavior), and both obey the same row law. `exact protocol` and `Exact<_>` close the tail.

Desugaring: `protocol Renderer { … }` becomes `type Renderer = TypeData::Surface({ #render(_, debug): (Document, debug: Bool) -> Image, #name: const () -> String, ... })`. It's a transparent alias, so equal rows mean the same type (`PROT-STRUCTURAL-EQ`).

**Relation to traits:** a protocol is related only through `<:`, never through `|=`. Trait conformance stays nominal and explicit, so `traits.md`'s "structural coincidence does not create conformance" holds unchanged.

### 5.3 The surface capabilities: source declarations

```telos
/// Compiler-derived for every behavior-bearing type: classes, data, traits,
/// `Meta<C>`, modules, `any Tr`, and protocol forms. No user conformances.
intrinsic trait Behavioral {
  /// The selector-keyed structural row of this type's routable and non-routable
  /// members, as seen from the evaluating module (SURF-ACCESS-RELATIVE).
  type Surface |= Protocol
}

/// Compiler-derived for protocol type forms (TypeData::Surface). Its type members are
/// the row primitives; every other surface operator is an alias over these.
intrinsic trait Protocol {
  /// Exact lookup: mirrors `respondsTo` (DSP exact phase).
  intrinsic type Lookup<Sel: Selector>: FieldLookup
  /// Exact, then rest-compatible lookup: mirrors `understands` (DSP-EXACT-BEFORE-REST).
  intrinsic type Resolve<Sel: Selector>: FieldLookup

  /// Keep / drop entries whose key satisfies the pattern. Tail: Projection(Pick<ρ, P>).
  intrinsic type Pick<P: SelectorPattern>: Type
  intrinsic type Omit<P: SelectorPattern>: Type
  /// Union; an entry present in both with non-equivalent routes is a static error.
  intrinsic type Merge<Other>: Type where Other |= Protocol
  /// Union; `Other` wins on shared keys.
  intrinsic type Override<Other>: Type where Other |= Protocol
  /// Presence edits.
  intrinsic type Optional<P: SelectorPattern>: Type
  intrinsic type AllOptional: Type
  /// Close the tail.
  intrinsic type Exact: Type
  /// Route maps (each entry's callable type rebuilt with F applied).
  intrinsic type MapResults<F: Type -> Type>: Type
  intrinsic type MapArguments<F: Type -> Type>: Type
}
```

In the specification's type-member classification, these are **domain-native** members, in **Intrinsic** form, budgeted like `UnorderedShape.Lookup<K>`. Each `: Type` member returns a protocol form. That is invariant `SURF-OPS-CLOSED`, checked by the intrinsic itself, so results conform to `Protocol` again and the operators chain: `S::Surface::Pick<P>::Omit<Q>`.

What `Surface` projects for each kind of type:

|Subject|`T::Surface`|Tail|
|---|---|---|
|`data D`|component getters plus `impl` members|**closed** (non-inheritable, representation-closed)|
|non-inheritable `class C`|instance methods through the hierarchy, plus `forward` stubs (§7.1)|**closed**|
|inheritable `class C`|same|**open**: a value of static type `C` may be a subclass with more methods|
|exact-case `D::Case(_)`|as for `D`|closed|
|`trait Tr`|requirements plus provided members, plus all supertraits' (elaborated)|open|
|`any Tr`|as for `trait Tr`|open|
|`Meta<C>`|class-side methods, following the parallel metaclass hierarchy|open, or closed if `C` is non-inheritable|
|module|the export table (ADR-0102 routes)|closed|
|protocol form|itself|as declared|

### 5.4 Membership as conformance: source declarations

```telos
/// Compiler-derived: `S |= Responds<Sel>` holds exactly when
/// `S::Surface::Lookup<Sel>` is `FieldLookup::Required(R)`; then `Route == R`.
/// Optional entries do not satisfy it; flow narrowing via `respondsTo` does (§5.6).
intrinsic trait Responds<Sel: Selector> {
  type Route |= CallShape
}

/// Compiler-derived: holds when `S::Surface::Resolve<Sel>` is `Required(R)`, including
/// a rest-capable entry; `Route` is that entry's callable type instantiated at `Sel`'s shape.
intrinsic trait Understands<Sel: Selector> {
  type Route |= CallShape
}
```

Derivation is the only evidence. There are no user `impl`s, and coherence holds by construction.

- When `S` is a type parameter, `S |= Responds<Sel>` must be **assumed** in a `where` clause.
- When `S` is a protocol whose fixed entries don't include `Sel` but whose tail is a row variable, `Lookup` is `Unknown` and the conformance can't be proven. It is stuck until the variable is resolved. That's the existing stuck-term rule.

### 5.5 Library aliases: complete definitions

```telos
// packages/universe/src/reflection/surface.telos (continued) — all transparent aliases

type SurfaceOf<T> = T::Surface

type RouteOf<S, Sel: Selector>  = <S as Responds<Sel>>::Route
type ArgsOf<S, Sel: Selector>   = <S as Responds<Sel>>::Route::Arguments
type ResultOf<S, Sel: Selector> = <S as Responds<Sel>>::Route::Result

type ResolvedArgsOf<S, Sel: Selector>   = <S as Understands<Sel>>::Route::Arguments
type ResolvedResultOf<S, Sel: Selector> = <S as Understands<Sel>>::Route::Result

type Pick<S, P: SelectorPattern>     = S::Surface::Pick<P>
type Omit<S, P: SelectorPattern>     = S::Surface::Omit<P>
type Remove<S, Sel: Selector>        = S::Surface::Omit<SelectorPattern.exactly(Sel)>
type Merge<A, B>                     = A::Surface::Merge<B::Surface>
type Override<A, B>                  = A::Surface::Override<B::Surface>
type Optional<S, P: SelectorPattern> = S::Surface::Optional<P>
type Exact<S>                        = S::Surface::Exact

type Readonly<S> =
  S::Surface::Omit<SelectorPattern.setters>::Omit<SelectorPattern.subscriptSetters>

type MapResults<S, F: Type -> Type>   = S::Surface::MapResults<F>
type MapArguments<S, F: Type -> Type> = S::Surface::MapArguments<F>
type Async<S>                         = MapResults<S, Task>      // Task: the concurrency library's deferred result

/// Method family fragment of S selected by a pattern (§7.5).
type FamilyOf<S, P: SelectorPattern> = Family<Pick<S, P>>
```

`SelectorPattern.exactly(_:)` is a `const` constructor of an exact pattern. Every alias is transparent, so inference sees through it and implied bounds are preserved.

### 5.6 Typing a send and narrowing

How a send `x.m(args)` with `x: T` is checked:

1. Form the concrete selector `sel` from the call shape.
2. If `T |= Responds<sel>`, the send is typed by `RouteOf<T, sel>`.
3. Otherwise, if `T |= Understands<sel>`, it is typed by the rest route.
4. Otherwise it is a static error. That covers inheritable classes too: their open tail says nothing about _which_ extra methods exist, so they can't be called statically.

These phases are the dispatch phases (`DSP-EXACT-BEFORE-REST`), so static typing and dynamic dispatch cannot disagree.

Narrowing for optional entries:

```telos
if x.respondsTo(#flush()) { x.flush() }   // in the branch: T |= Responds<#flush()> assumed
x.flush?()                                 // optional send; result Option<ResultOf<…>>
```

## 6. L4: messages and invocations

```telos
// packages/universe/src/reflection/message.telos — replaces native class Message

/// Erased record of a send: what dNU receives and what `perform` traffics in.
/// Built by the VM on a genuine terminal miss (DSP-DNU-ONLY-ON-MISS).
intrinsic data Message internal(
  selector: Selector,
  /// Positional lane, ordered labels and labeled values (ARG-COMPLETE-SHAPE-PRESERVED).
  arguments: Pack<***: Any>,
  /// Assigned value for Setter / SubscriptSet (SEL-SETTER-VALUE-EXTERNAL); None otherwise.
  assigned: Option<Any>,
)

impl Message {
  name -> String { selector.toString }
  /// Checked view against a reified argument-pack type; None on shape or type mismatch.
  native decode<A: CompletePack<Type>>() -> Option<A>
}
```

```telos
// packages/universe/src/reflection/invocation.telos

/// Typed invocation of selector `Sel` against surface `S`. VM-constructed only.
/// Not structural (holds a callable), so not a static value and not a type argument.
data Invocation<S, Sel: Selector> internal(
  arguments: ArgsOf<S, Sel>,
  continuation: Proceed<S, Sel>,
) where S |= Responds<Sel>

/// The continuation of an intercepted send: delivers the same selector to the
/// wrapped target. Native: closures only capture positional rest, while this
/// carries a complete pack.
native primitive class Proceed<S, Sel: Selector> is Function where S |= Responds<Sel> {
  native callWith(_ arguments: ArgsOf<S, Sel>) -> ResultOf<S, Sel>
}

impl<S, Sel: Selector> Invocation<S, Sel> where S |= Responds<Sel> {
  const selector -> Selector { Sel }
  proceed() -> ResultOf<S, Sel> { continuation.callWith(arguments) }
  proceed(with arguments: ArgsOf<S, Sel>) -> ResultOf<S, Sel> { continuation.callWith(arguments) }
  forward(to target: S) -> ResultOf<S, Sel> { target.perform(Sel, ***arguments) }
  message -> Message { … }   // erased view
}
```

Design points:

- **`selector` is derived from the static parameter `Sel`, not stored.** Storing it again could disagree with the type.
- **The continuation is a component named `continuation`.** A component `proceed` (a getter) next to the method `proceed()` would be legal, since getter and method are distinct selectors, but needlessly confusing.
- **`forward(to:)` is typed.** `target: S` together with `S |= Responds<Sel>` gives the result type, so `perform`'s erasure doesn't leak to callers.
- **Variance:** invariant in `S` and `Sel`, because `ArgsOf` appears in both argument and result position of `proceed(with:)`.
- **Matching on `Sel` refines types** through TYPE001's GADT machinery: inside `match Sel { #render(_, debug) => … }`, the equation `Sel == #render(_, debug)` holds, so `ArgsOf` and `ResultOf` reduce.

## 7. L5: routing without misses

### 7.1 Compile-time delegation with `forward`

```telos
class LoggingRenderer {
  private let target: Renderer
  forward Renderer to target

  render(_ doc: Document, debug: Bool) -> Image {
    System.print("render")
    target.render(doc, debug: debug)
  }
}
```

**Rules:**

1. **Target.** In `forward T to m`, `m` is a field or getter of type `U` with `U::Surface <: T::Surface`.
2. **Stubs.** For each **routable, `Required`** entry `sel` of `T::Surface`, accessible from the declaring module, that the class does not declare itself, the compiler emits a real method `sel` whose body is `m.sel(***arguments)`. A generic route gets a generic stub.
3. **Optional entries are not forwarded** unless `U` has them `Required`. Otherwise the class would claim `respondsTo` for something the target may not have.
4. **Conflicts.** Two `forward` clauses that provide the same `sel` are an error unless the class declares `sel` itself.
5. **Sacred selectors** are never stubbed.
6. **Surface.** `Self::Surface = Declared ⊕ Forwarded` (closed if the class is non-inheritable).
7. **Effects.** Stubs are ordinary methods, so effects are transparent: the route's own, not the `DoesNotUnderstandBoundary`.
8. **Generic `T`.** Stubs are generated per reified instantiation, by the same mechanism as §7.3.

Precedents: Kotlin class delegation (`by`), Go embedding.

Patterns combine with it: `forward Pick<Renderer, #render...> to target`.

### 7.2 Interceptors

```telos
// packages/universe/src/reflection/interception.telos

/// Rank-2 handler over every selector of S. `proceed` is the handler's `resume`.
trait Interceptor<S> {
  around<Sel: Selector>(_ invocation: Invocation<S, Sel>) -> ResultOf<S, Sel>
    where S |= Responds<Sel>
}
```

```telos
data Timing()
impl<S> Interceptor<S> for Timing {
  around<Sel: Selector>(_ inv: Invocation<S, Sel>) -> ResultOf<S, Sel> where S |= Responds<Sel> {
    let start = Clock.monotonic.now
    let result = inv.proceed()
    System.print("\(inv.selector) took \(Clock.monotonic.now - start)")
    result
  }
}

data RedactDebug()
impl Interceptor<Renderer> for RedactDebug {
  around<Sel: Selector>(_ inv: Invocation<Renderer, Sel>) -> ResultOf<Renderer, Sel>
    where Renderer |= Responds<Sel>
  {
    match Sel {
      #render(_, debug) => inv.proceed(with: (inv.arguments.0, debug: false))
      _ => inv.proceed()
    }
  }
}
```

### 7.3 Proxies: synthesized classes

```telos
native class Proxy {
  /// Synthesizes (and caches per (T::Surface, viewing module)) a non-inheritable class whose
  /// method table has one stub per routable entry of T::Surface. Each stub builds an
  /// Invocation and calls `interceptor.around`, with the continuation sending to `target`.
  native Self.of<T, I>(_ target: T, via interceptor: I) -> T::Surface
    where I |= Interceptor<T::Surface>
}
```

Properties:

- **The result type is the surface, `T::Surface`, not `T`.** A proxy is not an instance of `T`'s class, so returning a nominal `T` would be unsound.
- **The proxy has real methods.** `methodFor` and `respondsTo` see the stubs, inline caches work, and `DSP-DNU-ONLY-ON-MISS` holds: an unknown selector reaches the proxy's _ordinary_ dNU and raises `MessageNotUnderstood`.
- **Stacking.** `Proxy.of(Proxy.of(x, via: a), via: b)` runs `b`, then `a`, then `x`, because each continuation sends to the next target.
- **Identity.** A proxy is a distinct object. Sacred identity selectors are not intercepted.

### 7.4 Capabilities: views versus enforcement

```telos
// packages/universe/src/reflection/capability.telos
native class Capability {
  /// Exact-surface proxy: only P's entries are routable; anything else, including
  /// `perform`, reaches the proxy's ordinary dNU and raises.
  native Self.attenuate<P, T>(_ value: T) -> P::Surface::Exact where T::Surface <: P::Surface
}
```

```telos
let view: Readonly<Account> = account                         // static view: setters not callable statically
let cap = Capability.attenuate<Readonly<Account>, Account>(account)   // runtime enforcement
```

A static view and runtime enforcement are separate operations, as in the E and Caja membrane designs. Use the first for API hygiene, the second for authority.

### 7.5 Typed families

```telos
native primitive class Family<P> is Function where P |= Protocol {
  native receiver -> Any
  native spec -> FamilySpec                 // data FamilySpec { Exact(Selector), Pattern(SelectorPattern) }
}

let f = &renderer.render...                 // f: Family<Pick<Renderer, #render...>>
f(doc)                                      // route #render(_)
f(doc, debug: true)                         // route #render(_, debug)
```

- `FamilySpec` is the surface image of the checker's existing `BehavioralFamilySpec { Exact, Pattern }` (`checker/associated.rs:108`).
- A family stays **live** (`FAM-BOUND-LOOKUP-LIVE`). Its static type is the fragment, which is stable because classes are closed (and see §8.3 for `class=`).
- Activation keeps the selector kind explicit (`FAM-ACTIVATION-KIND-EXPLICIT`). The call shape picks the unique fragment entry, so the result type is that entry's `Result`.
- `MethodFamily` and `BoundMethodFamily` remain snapshots, now typed by the same fragment.

## 8. L6: reflection boundary

### 8.1 Runtime surfaces through `TypingContext`

```telos
intrinsic data SurfaceEntry(
  selector: Selector,
  presence: Presence,
  signature: CallableSignature,
  routable: Bool,
)
intrinsic data SurfaceDescriptor(
  entries: PositionalPack<SurfaceEntry>,
  tail: SurfaceTail,                  // Closed | Open
)

impl TypingContext {
  native surface(of type: TypeDescriptor) -> TypingResult<SurfaceDescriptor>
}
```

The context's authority decides what is visible:

- `RuntimePublic` returns the exported surface;
- `ToolingDebug` returns everything;
- `Proof` returns the static row.

That's `SURF-ACCESS-RELATIVE` at runtime. The runtime object comes from a new `reify_surface`, next to `reify_callable_signature` in `telos-core/src/typing/reify.rs`, and is generated from the same artifact tables as the static `T::Surface`. That's `SURF-PHASE-COHERENT`.

### 8.2 Typed `Behavior` and the descriptors as data

```telos
native primitive class Behavior is Object {
  native superclass -> Option<Behavior>
  native name -> String
  native methods -> MethodTable                       // was Dynamic
  native >>(_ spec: FamilySpec) -> MethodFamily       // was Dynamic
  native surface(in context: TypingContext) -> TypingResult<SurfaceDescriptor>
  hasInstance(_ value: Any) -> Bool { … }
}
```

These are currently native class hierarchies, and become closed `data` sums:

- `TypingResult`: `Known | Unknown | Invalid | Unavailable | DynamicBoundary | Blocked | Cancelled | BudgetExceeded | InternalFailure`;
- `TypeRelationResult`;
- `MemberLookupResult`;
- `TypeDescriptor`: `Applied | Union | Tuple | Record | Callable | Lambda | Special | SelfType | Surface`.

Behavior goes in `impl`. Leaf descriptors are interned, so hot `reify_type_form` paths don't allocate.

`superclass=(_)` is removed from the public `Behavior` surface, or limited to `ToolingDebug`. Changing a superclass at runtime contradicts closed classes and invalidates surfaces.

### 8.3 Guard on `Object#class=(_)`

`class=` is allowed only if the new class's surface is a subtype of the old one, checked on the reified surfaces. Otherwise it raises. That keeps protocol-typed references and typed families sound. Invariant `SURF-CLASS-CHANGE-MONOTONE`.

## 9. dNU after the change

```telos
// packages/universe/src/object/object.telos
native doesNotUnderstand(_ message: Message) -> Never
```

- An override may declare another result type. **Overrides contribute nothing to `Surface`.** A static send of an undeclared selector is a type error whether or not dNU is overridden.
- `Dynamic` receivers and `perform` behave exactly as today, so `Tuple`'s dNU, `Module#doesNotUnderstand`, and the dispatch and family fixtures are unchanged in behavior.
- **Migrating the dNU-proxy fixture.** `dispatch_dnu_proxy_forwards.telos` stays as a regression test of dynamic behavior. Its typed counterpart is a new fixture using `forward`.

## 10. Errors

### 10.1 The trait and its refinements

```telos
// packages/universe/src/errors/error.telos

/// Behavioral contract of every raisable value. Dispatchable, so `any Error` is well-formed.
trait Error {
  message -> String
  cause -> Option<any Error> { None }
  /// `throw e` lowers to `e.raise()` (DIAG001). The native primitive builds
  /// RuntimeError::Raise { error, rendered, traceback, help }.
  native raise() -> Never
}

/// Ratified supertrait form: an obligation (impls must prove Self |= Error) plus an
/// elaborated implied bound (T |= NetworkError entails T |= Error).
trait NetworkError |= Error {
  host -> Option<String>
}

trait IoError |= Error {
  path -> Option<Path>
}
```

### 10.2 `data` errors with combined conformance

```telos
data DnsError(hostname: String, reason: String)

impl Error + NetworkError for DnsError {
  message -> String { "dns \(hostname): \(reason)" }
  host -> Option<String> { Some(hostname) }
}

data FileError {
  NotFound(_ path: Path)
  PermissionDenied(_ path: Path)
}

impl Error + IoError for FileError {
  message -> String {
    match self {
      FileError::NotFound(p) => "not found: \(p)"
      FileError::PermissionDenied(p) => "permission denied: \(p)"
    }
  }
  path -> Option<Path> {
    match self { FileError::NotFound(p) => Some(p); FileError::PermissionDenied(p) => Some(p) }
  }
}
```

**Rules for combined impls**, the ratified `impl A + B for C`:

- **Splitting.** The block is pure sugar that splits into one conformance per trait. Each member is assigned to the unique trait in the set that requires its selector.
- **Collisions.** A selector required by two different traits in the set is an error unless written qualified. That's supertrait rule S4.
- **Clash with components.** A member whose selector clashes with a `data` component getter of a different type is an error. That's why the component above is `hostname`, not `host`: `host -> String` would clash with `host -> Option<String>`.
- **Coherence and ownership** are checked per split conformance.

### 10.3 `MessageNotUnderstood` and other core errors

```telos
data MessageNotUnderstood(
  receiverType: TypeDescriptor,
  message: Message,
  suggestions: PositionalPack<Selector>,
)
impl Error for MessageNotUnderstood {
  message -> String { "\(receiverType) does not understand '\(message.selector)'" }
}
```

Problem: the component `message` (getter, type `Message`) clashes with the requirement `Error.message -> String`. Rename the component to `sent: Message`. The same discipline applies to every migrated error.

The native primitive `object_does_not_understand` (`primitive/object.rs:361`) keeps computing suggestions, then builds the `data` value instead of a 2-field class instance.

`IndexError`, `KeyError`, `SliceError` and `DuplicateKeyError` become one sum: `data IndexingError { Index(…), Key(…), Slice(…), DuplicateKey(…) }`, with `impl Error`.

### 10.4 Catching

- `Block#on(_)(_)` matches through `TypeTest`:
    - a concrete type: `on(DnsError)`;
    - an exact case: `on(FileError::NotFound(_))`;
    - a trait: `on(NetworkError)`, decided by the runtime conformance environment, and covering every implementor by the supertrait rule.
- The bound value has the matched type, or `any NetworkError` for a trait.
- Upcasting `any NetworkError <: any Error` follows from the supertrait rule. At runtime it's one more conformance lookup on the same reified type.

### 10.5 `Result`

```telos
data Result<T, E> {
  Ok(_ value: T)
  Err(_ error: E)          // renamed from `Error` to free the name for the trait
}

impl<T, E> Result<T, E> where E |= Error {
  get() -> T { match self { Result::Ok(v) => v; Result::Err(e) => e.raise() } }
}

impl<T> Block<T> {
  attempt() -> Result<T, any Error> { … }   // throw → value bridge (DIAG001)
}
```

`E` stays unconstrained on the type. Error-specific operations are conditional.

### 10.6 Migration of the error root

ADR-0031 admits `Error` as the raisable root, so changing it needs an amendment. Steps:

1. Add `trait Error`.
2. Rename the native root class to `ErrorObject`, with `impl Error for ErrorObject`. Existing `class X is ErrorObject` subclasses keep working.
3. Move universe errors to `data` one module at a time.
4. Make `raise` accept `any Error`.
5. Deprecate subclassing `ErrorObject`, then remove it.

`RuntimeError::Raise` is unchanged: origin and traceback stay outside the value, per ADR-0062.

## 11. Worked example: everything together

```telos
protocol Store {
  get(_ key: String) -> Option<Bytes>
  put(_ key: String, _ value: Bytes) -> Unit
  delete(_ key: String) -> Unit
}

class DiskStore { … }                                    // DiskStore::Surface <: Store

class CachedStore {
  private let backing: Store
  private let cache: Map<String, Bytes>
  forward Store to backing                               // stubs for put, delete
  get(_ key: String) -> Option<Bytes> { cache.get(key).orElse { backing.get(key) } }
}

let audited: Store = Proxy.of(CachedStore(DiskStore()), via: Timing())
let reader: Pick<Store, #get(_)> = audited               // static view
let cap = Capability.attenuate<Pick<Store, #get(_)>, Store>(audited)   // enforced

type R = ResultOf<Store, #get(_)>                        // == Option<Bytes>
let gets: FamilyOf<Store, #get...> = &audited.get...
```

## 12. Invariants

|ID|Statement|
|---|---|
|`SURF-ROW-KIND`|Surfaces are rows of kind `SelectorRow`. Their entries are callable types.|
|`SURF-WIDTH-SUB`|`A <: B` iff every `Required` entry of `B` is `Required` in `A` with a compatible route, and every `Optional` entry of `B`, where present in `A`, is compatible.|
|`SURF-ROUTE-VARIANCE`|Arguments are contravariant, results covariant, and `const` is a covariant attribute.|
|`SURF-ACCESS-RELATIVE`|`T::Surface` contains exactly the entries accessible from the evaluating module or `TypingContext` authority.|
|`SURF-PHASE-COHERENT`|The static `T::Surface` and the runtime `SurfaceDescriptor` come from the same artifact tables.|
|`SURF-OPS-CLOSED`|Every `Protocol` operator returns a protocol form.|
|`SURF-SACRED-NONROUTABLE`|Sacred selectors appear as non-routable entries. They can't be omitted, forwarded or intercepted.|
|`SURF-CLASS-CHANGE-MONOTONE`|`class=` keeps the surface the same or grows it (by subtyping).|
|`PROT-STRUCTURAL-EQ`|Protocol forms with equal rows are the same type.|
|`PROT-SUBTYPE-ONLY`|Protocols relate by `<:` only. Nothing structural produces `\|=`.|
|`PROT-OPEN-DEFAULT`|Protocol forms are open unless `exact`.|
|`RSP-DERIVED-ONLY`|`Responds`, `Understands`, `Behavioral`, `Protocol` and `CallShape` have only compiler-derived evidence.|
|`RSP-PHASE-ORDER`|Static send typing consults `Responds`, then `Understands`, matching `DSP-EXACT-BEFORE-REST`.|
|`FWD-REAL-METHODS`|`forward` and `Proxy.of` route through real methods, never through dNU.|
|`FWD-OPTIONAL-NOT-CLAIMED`|Optional entries are not forwarded unless the target has them `Required`.|
|`INV-VM-CONSTRUCTED`|`Invocation`, `Proceed` and `Message` have constructors outside user authority.|
|`INV-SELECTOR-DERIVED`|`Invocation.selector` is the reified `Sel`, never stored state.|
|`CAP-VIEW-NOT-ENFORCEMENT`|Static views don't restrict `perform`. Only `attenuate` does.|
|`DNU-NO-SURFACE`|dNU overrides contribute nothing to any surface.|
|`ERR-DATA-ONLY`|Concrete universe errors are `data`. Categories are traits.|
|`ERR-ORIGIN-OUTSIDE`|Origin and traceback live in `Raise`, never in the error value.|

## 13. Implementation map

| Area                       | Change                                                                                                                                | Location                                                                              |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Kinds                      | `Kind::SelectorRow`                                                                                                                   | `telos-semantic/src/types/kind.rs`; `type-level-domains.md`                           |
| Rows                       | `RowData<K>`, `SurfaceRowData`; solver reused                                                                                         | `types/row.rs`, `types/row_solver.rs`                                                 |
| Type forms                 | `TypeData::Surface(SurfaceRowId)`; selector `Exact`                                                                                   | `types/store.rs`                                                                      |
| Syntax                     | `protocol` and `exact protocol` declarations, anonymous `protocol { }` types, `**R` surface binders, `forward T to m`, `flush()?`     | `telos-ast`                                                                           |
| Derived capabilities       | `Behavioral`, `Protocol`, `Responds`, `Understands`, `CallShape` evidence                                                             | `derived_conformance.rs`, `impls.rs` (`ConformanceEvidence`)                          |
| Intrinsic members          | `Lookup`, `Resolve`, `Pick`, `Omit`, `Merge`, `Override`, `Optional`, `AllOptional`, `Exact`, `MapResults`, `MapArguments`            | `telos-semantic` type-member evaluation (budgeted)                                    |
| Send typing                | Responds-then-Understands phase order; narrowing via `respondsTo`                                                                     | expression checker                                                                    |
| `forward`                  | stub synthesis and conflict checks                                                                                                    | semantic layer plus compiler method emission                                          |
| Typed families             | `Family<P>` from `BehavioralFamilySpec`                                                                                               | `checker/associated.rs`, `denotation.rs`                                              |
| Supertraits                | header obligation, elaboration, member resolution (as ratified)                                                                       | `traits.rs`, `impls.rs`, `trait_dispatch.rs`, `generic_evidence`                      |
| `any Tr`                   | formation (dispatchable closure), coercion, upcasting                                                                                 | semantic layer; dispatch through the conformance environment in `vm/dispatch.rs:1411` |
| Combined impls             | split per trait, then per-split coherence                                                                                             | `impls.rs`                                                                            |
| Message                    | `data` construction                                                                                                                   | `vm/send.rs:1507` (`new_message`)                                                     |
| dNU                        | signature `(Message) -> Never`; `data MessageNotUnderstood`                                                                           | `primitive/object.rs:361`, `object.telos:76`                                          |
| Proxy, Capability, Proceed | class synthesis and caching; stubs; `Invocation` construction                                                                         | new `telos-core/src/primitive/proxy.rs`                                               |
| Reflection                 | `reify_surface`; `data` result and descriptor sums                                                                                    | `typing/reify.rs`, `universe/mod.rs` (`TypingClasses`)                                |
| `class=` guard             | surface-monotonicity check                                                                                                            | `Object#class=(_)` primitive                                                          |
| Universe                   | `reflection/{selector,message,invocation,surface,interception,capability}.telos`, `errors/*`, `result.telos`, `object/behavior.telos` | `packages/universe/src`                                                               |
| Artifacts                  | surface tables per module (for `SURF-PHASE-COHERENT`)                                                                                 | `telos-compiler-artifact`                                                             |

## 14. Specifications and decision records

1. **ADR:** behavioral surfaces are selector-keyed rows; protocols are structural types related by `<:`. Adds `objects/protocols.md` and `typing/type/type.surface-row.md`, and makes T0700–T0721 parametric.
2. **ADR:** derived surface capabilities (`Behavioral`, `Protocol`, `Responds`, `Understands`, `CallShape`), with the type-member forms they use.
3. **ADR:** routing goes through real methods (`forward`, `Proxy.of`, `Capability.attenuate`). Adds `callables/forwarding.md` and reaffirms `DSP-DNU-ONLY-ON-MISS`.
4. **ADR:** reflection objects are `data` (selectors, messages, invocations, typing results and descriptors). Amends `callables/reflection.md` and `typing/runtime-reflection.md`.
5. **ADRs:** supertraits, `any Tr`, combined impls (ratified). Amend `objects/traits.md` and `generic-constraints.md`.
6. **ADR:** errors are `data` conforming to `trait Error`. Amends ADR-0031 and ADR-0062, rebases DIAG001.C1.P1, and renames the case `Result::Error` to `Err`.

## 15. Phases

1. **P1: selector and message data.** `Selector`, `SelectorPattern`, `Message` and the typing-result sums as `data`, with `Any` replacing `Dynamic` in their components. No change in semantics.
2. **P2: supertraits, `any Tr`, combined impls.** Ratified. Independent of surfaces.
3. **P3: surface kernel.** `SelectorRow`, `TypeData::Surface`, `protocol`, `Behavioral`, `CallShape`, `Responds`/`Understands`, send typing.
4. **P4: operators and aliases.** The `Protocol` members, `universe.reflection.surface`, typed families.
5. **P5: `forward`.** The first typed routing path. Adds typed fixtures next to the dNU ones.
6. **P6: `Invocation`, `Proceed`, `Interceptor`, `Proxy.of`, `Capability.attenuate`.**
7. **P7: error migration.** Needs P1 and P2. Can run in parallel with P3–P6.
8. **P8: typed `Behavior`, `reify_surface`, the `class=` guard.**

## 16. Open decisions

1. **`Kind::SelectorRow` versus generalizing `Row`.** I recommend `SelectorRow`. Existing kind values and serialized artifacts stay unchanged, and the shared implementation is internal (`RowData<K>`).
2. **Result bounds on type members.** The specification's member form is `name<…>: Domain`. Should a member returning "a protocol type" be written `: Type` plus `SURF-OPS-CLOSED`, or should the form gain a conformance bound (`|= Protocol`)? The conformance bound is cleaner if the grammar can take it.
3. **Constructor visibility syntax** for `intrinsic data … internal(…)`: confirm the exact form for primary constructors in `data-objects.md`.
4. **Name of `CallShape`.** Check for collisions with `CallableType` and `CallableSignature` in the reflection namespace.
5. **The deferred-result type behind `Async`** (`Task`, `Fiber`, or a completion type). That's the concurrency library's decision.
6. **Optional-route narrowing.** Should `respondsTo` narrowing also apply to `Understands` (rest routes), or only to exact entries? I recommend exact only, matching `respondsTo` as opposed to `understands`.
7. **Cache key for proxy classes.** I recommend (surface descriptor, viewing module), for exact access semantics.