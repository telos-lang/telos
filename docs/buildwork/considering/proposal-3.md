# Revised model: typed surfaces, forwarding, reflection and errors

The research findings change the design in five important ways. This revision corrects each one against the current specification and implementation; section 0 lists them. The core idea survives: behavior described as a row keyed by selectors, with reflection objects as `data`. But how forwarding works, where structural typing sits relative to traits, and how errors get their existential all change substantially.

## 0. What the findings change

| Earlier proposal                                                                                                        | Finding                                                                                                                                                                                                                                                                     | Revision                                                                                                                                                                                                                                             |
| ----------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A typed `doesNotUnderstand` contributes a _typed tail_ to the class surface, and `Proxy` routes every send through dNU. | **`DSP-DNU-ONLY-ON-MISS`**: dNU may be entered only for a genuine terminal miss, never as intentional routing (`callables/dispatch.md`).                                                                                                                                    | Forwarding and interception become **generated real methods**: a `forward` clause at compile time, synthesized proxy classes at runtime. dNU stays miss-only. Its argument becomes a typed `Message`, and it **adds nothing** to the static surface. |
| `protocol` gives structural conformance, sitting beside traits.                                                         | Traits are nominal and explicit. "Structural member coincidence does NOT create conformance." The constraint table separates `:`, `\|=`, `<:` and `==`.                                                                                                                     | A protocol is a structural **type**, related only by **`<:`**, never by `\|=`. Trait conformance stays nominal and untouched. This puts protocols next to Record and Tuple subtyping, where structural relations already live.                       |
| `trait NetworkError: Error`, `Any<Error>`                                                                               | Supertraits, trait objects and `dyn`/`any Trait` are **reserved and unspecified**.                                                                                                                                                                                          | Supertraits stay deferred: error grouping uses `data` sums and conjunction. **One narrow existential**, `any Tr`, is specified for dispatchable traits only. Runtime conformance environments already support it.                                    |
| `SelectorKind { Unary, Keyword, Getter, Setter, Operator, Subscript, Variadic }`; "one key, one route"                  | The kinds are `Getter`, `Setter`, `Method`, `SubscriptGet`, `SubscriptSet`. The base is `Named \| Subscript`. A slot is `Positional \| Label`. Dispatch phase 2 is **compatible rest-capable lookup**.                                                                      | `Selector` data corrected. Row lookup models **exact lookup**, which corresponds to `respondsTo`, separately from **rest-compatible lookup**, which corresponds to `understands`.                                                                    |
| `enum` category                                                                                                         | There is no `enum` keyword; a `data` declaration with a sum body is a closed sum.                                                                                                                                                                                           | All sums written as `data`.                                                                                                                                                                                                                          |
| Surface operators as `const fn` over `Type`                                                                             | The specification already has **type members**: inherent, associated or domain-native, with forms Requirement, Alias, Intrinsic and Native. It has static `type` definitions under budgets (`BudgetExceeded`), and `intrinsic type Lookup<K: FieldKey>: FieldLookup`.       | Operators are **intrinsic type members** of a `Surface` domain, using the existing machinery. No new evaluator concept.                                                                                                                              |
| Generalizing rows (abstract)                                                                                            | `KindData::Row { field: TypeId }`, `RecordRowData { fields, tail }`, `RecordRowTail::{Closed, Anonymous, Parameter, Projection}`, the row solver with lack constraints. `TypeData` already has `Exact(StaticValueId)`, `StaticData`, `Family(FamilyTypeId)` and `Callable`. | Concrete plan: parameterize `KindData::Row` by **key domain**, reuse `RecordRowData` and the solver, use `Exact` for singleton selectors, and **build protocol fragments on the existing `Family` type**.                                            |
| A separate raise envelope                                                                                               | `RuntimeError::Raise { error, rendered, traceback, help }` is already the single surface unwind (ADR-0008). `throw expr` lowers to `expr.raise()` (DIAG001).                                                                                                                | Origin and traceback stay in `Raise`. The `Error` trait supplies a default `raise()`. DIAG001 gets rebased onto `data` errors.                                                                                                                       |
| Worries about method replacement and const snapshots                                                                    | Classes are closed: no reopening, no runtime class mutation.                                                                                                                                                                                                                | That risk mostly goes away. **`Object#class=(_)`** is the one exception and gets its own rule (§3.5).                                                                                                                                                |

## 1. Principles

1. **The nominal core stays nominal.** Classes, `data` and traits keep their identity rules. Nothing structural ever produces `|=`.
2. **Structural typing goes through `<:`.** Records, tuples and now protocols are structural _types_. A value belongs to a protocol type by structural subtyping of its surface, which is the same kind of judgment as `{ a: Int, b: String } <: { a: Int, ... }`.
3. **Routing is never a miss.** Every typed forwarding or interception path goes through _real methods_ that `methodFor` and `respondsTo` can see. dNU stays a reflective, miss-only fallback, and its effect boundary (`EffectOpaqueReason::DoesNotUnderstandBoundary`) stays where it is.
4. **Reflection objects are `data`.** They're immutable and have no allocation identity, which makes them usable as static values where they're structural.
5. **Errors are `data` that conform to a trait.** Grouping uses `data` sums. The single existential needed (`any Error`) is specified narrowly.
6. **Reuse the machinery.** The row solver, type members, `Exact` singleton types, GADT refinement (TYPE001), runtime conformance environments, `Raise`. No new evaluator, no new dispatch phase.

## 2. Selectors and patterns as `data`

```telos
data SelectorBase {
  Named(_ name: Symbol)
  Subscript
}

data SelectorKind { Getter; Setter; Method; SubscriptGet; SubscriptSet }

data SelectorSlot {
  Positional
  Label(_ name: Symbol)
}

/// Structural selector identity. Positional slots precede labeled slots; a setter's
/// assigned value is not a slot (callables/selectors.md).
structural data Selector {
  base: SelectorBase
  kind: SelectorKind
  slots: List<SelectorSlot>
}

structural data SelectorPattern {
  base: SelectorBase
  kind: SelectorKind
  prefix: List<SelectorSlot>
  open: Bool                 // `...` gap
}
```

`Selector` is the surface image of `telos-common/src/selector.rs::Selector`, field for field. The canonical encoder stays the one source of truth (ADR-0011). Every surface value is produced by decoding an interned `Symbol`, and `encode(decode(s)) == s` holds by construction. The runtime keeps its compact `Symbol` IDs in method dictionaries and inline caches. The `data` value is materialized only when reflected. It is **structural static data**, so `<Sel: Selector>` is a legal static value parameter. The static type of a literal `#render(_, debug)` is the singleton `Exact(#render(_, debug))`, which `TypeData::Exact(StaticValueId)` already supports. No new type form is needed.

The surface API becomes total and typed. The `Dynamic` parameters on `Self.call`/`from`/`new` are replaced by `Self.parse(_ text: String) -> Result<Selector, SelectorSyntaxError>`, plus literal syntax. Equality and hashing are derived, because these are `data` values.

```telos
impl SelectorPattern {
  const matches(_ s: Selector) -> Bool { … }        // pure, so usable by type members
}
```

## 3. Surfaces and protocols

### 3.1 Row kinds by key domain

The minimal change at the kind level is to give the row kind a **key domain**:

```rust
// telos-semantic/src/types/kind.rs (sketch)
pub enum RowKeyDomain { Field, Selector }

pub enum KindData {
    Row { keys: RowKeyDomain, field: TypeId },   // was Row { field }
    // …
}
```

`KindId::ROW_OF_TYPE` becomes `Row { keys: Field, field: Type }`, so existing records are unchanged. `RecordRowData` and `RecordRowField` become generic over the key, or `FieldKey` gets a selector arm in canonical sort order _only inside the selector-domain kind_. The solver (`row_solver.rs`) is reused unchanged: lack constraints, zonking and tail unification don't care what the keys are. That makes the type-theoretic claim exact. Telos has **one row calculus**, with two key domains. The record laws T0700–T0721 are stated once, parametrically, and checked for both domains.

### 3.2 Protocol types

```telos
protocol MaybeFlush {
  flush()? -> Unit
}
```

This desugars to a transparent alias over a selector-keyed row whose entries are callable types:

```telos
type MaybeFlush = Protocol<{ #flush()?: () -> Unit, ... }>
```

- **Openness.** The desugaring adds `...` explicitly. The record law "closed targets reject surplus" therefore stays unchanged, and width subtyping for protocols follows from the existing open-tail rule rather than a special case.
- **Presence.** `?` reuses `StructuralMemberPresence::Optional`. Calling an optional row requires narrowing: an optional send, or `if x.respondsTo(#flush())`.
- **Entries** are `TypeData::Callable` signatures. The selector already distinguishes getter from setter from method, so there is no `Route` sum. The `const` attribute on an entry follows the covariance rule settled earlier.
- **Relation.** `x: MaybeFlush` holds when `Surface<typeof x> <: MaybeFlush`. There is never a `|=`. Traits stay nominal.
- **Implementation anchor.** `TypeData::Family(FamilyTypeId)`, the _structural member family_, is the closest existing construct. A protocol should be **a row of family members**, not a parallel invention: `Protocol<R>` is the row, and `Family<Pick<S, P>>` is a fragment of it. This needs a bounded check of what `FamilyTypeId` carries today; I haven't confirmed it.

Naming: reusing `protocol` is fine, now that the archived legacy use is gone. The specification has to say in its first sentence that **protocols are types (`<:`) and traits are contracts (`|=`)**. That one sentence settles the "no structural conformance" principle.

### 3.3 `Surface`: projecting behavior types

`Surface` is a **domain-native intrinsic type member**:

```telos
intrinsic type Surface<T>: Protocol      // static projection, budgeted
```

|Subject|Surface|
|---|---|
|`class C`|instance-side methods through the hierarchy, **closed**|
|`data D`|its component getters, plus `impl` methods, closed|
|`trait Tr`|requirements and provided members, open|
|`Meta<C>`|class-side methods, following the parallel metaclass hierarchy|
|module|the export table, which ADR-0102 already treats as routes, closed|
|protocol|itself|

Two refinements are required by the specification:

1. **Surfaces depend on the viewing context.** An inaccessible method is an access violation, not a miss (`DSP-ACCESS-NOT-MISS`). So `Surface<T>` is computed **as seen from the module evaluating it**. A proxy or forwarder built in module M can only cover selectors M can reach. Without this rule, a proxy would launder access.
2. **Exact versus rest-compatible.** Rows contain _declared_ selectors. A rest-capable method row covers many concrete selectors. That gives two lookups:

```telos
intrinsic type Lookup<S, Sel: Selector>: FieldLookup       // exact; mirrors respondsTo
intrinsic type Resolve<S, Sel: Selector>: FieldLookup      // exact, then rest-compatible; mirrors understands
```

`Has<S, Sel>` uses `Lookup`. A send is typed with `Resolve`, in the same phase order as the dispatcher (exact, then rest-compatible, then miss). So static typing and dispatch can't diverge.

Sacred selectors (ADR-0016) appear in surfaces as **non-routable** entries. They're present for typing but cannot be forwarded, intercepted or omitted. `Omit<S, #==(_)>` is a static error.

### 3.4 Runtime projection

At runtime, `Surface` goes through the **existing typing-reflection boundary**. There are no mirrors, and the explicit capability boundaries in `TypingContext` stay:

```telos
typing.surface(of: type, from: module) -> TypingResult<SurfaceDescriptor>
```

`SurfaceDescriptor` is `data`, a list of `SurfaceEntry { selector, presence, signature, routable }`, produced by a new `reify_surface` next to `reify_callable_signature` in `telos-core/src/typing/reify.rs`.

### 3.5 `Object#class=(_)`

This is the only remaining way for an object's surface to change at runtime, and it is unsound against static protocol types. Rule: `class=` is allowed only when the new class's surface is a **subtype** of the old class's surface, checked at runtime against the reified surfaces. Otherwise the call raises. Protocol-typed references then stay valid. This is the typed counterpart of Smalltalk's `become:` caveats.

## 4. Forwarding and interception without dNU

### 4.1 Compile-time delegation: a `forward` clause

```telos
class Logged<S> {
  let target: S
  forward S to target            // synthesize a stub per routable selector of Surface<S>
                                 // not declared in Logged itself
  render(_ doc: Document, debug: Bool) -> String {   // explicit override wins
    log("render"); target.render(doc, debug: debug)
  }
}
```

The compiler generates real methods. `methodFor(#greet)` returns a stub, `respondsTo` is true, inline caches work normally, and the effect summary is _transparent_: it's the route's own effects, not the `DoesNotUnderstandBoundary`. The static surface is:

```text
Surface<Logged<S>> = Declared(Logged) ⊕ Omit<Surface<S>, keys(Declared(Logged))>
```

Precedents: Kotlin's class delegation `class D(b: B) : B by b`, which generates forwarding methods; Go's struct embedding, which promotes methods; and the Smalltalk practice this replaces, a dNU forwarder (now ruled out by the invariant). When `S` is a type parameter, stubs are generated per reified instantiation (§4.3). When `S` is a static type, they're generated at compile time.

### 4.2 Interception: `Interceptor`, `Invocation` and synthesized proxy classes

```telos
trait Interceptor<S> {
  around<Sel: Selector>(_ inv: Invocation<S, Sel>) -> ResolveResult<S, Sel>
    where Has<S, Sel>
}

native class Proxy {
  Self.of<S, I>(_ target: S, via interceptor: I) -> S where I |= Interceptor<S>
}
```

`Proxy.of` **synthesizes a class per (surface, viewing module)** and caches it. It's interned like a descriptor. Every routable selector in `Surface<S>` gets a stub that builds an `Invocation<S, Sel>` and calls `interceptor.around(inv)`, with `proceed` bound to a send of the same selector to `target`. This is the Java `java.lang.reflect.Proxy` design, which generates one proxy class per interface set and routes calls through an `InvocationHandler`. Here, though, the handler is typed: rank-2 over `Sel`, with GADT refinement. The proxy never misses, so `DSP-DNU-ONLY-ON-MISS` holds. A genuinely unknown selector sent to a proxy reaches the proxy's ordinary dNU and raises `MessageNotUnderstood`, as for any other object.

```telos
/// VM-constructed; constructor visibility `internal` so user code cannot forge one.
data Invocation<S, Sel: Selector> where Has<S, Sel> {
  internal init(arguments: ArgsOf<S, Sel>, proceed: (***ArgsOf<S, Sel>) -> ResolveResult<S, Sel>)

  arguments: ArgsOf<S, Sel>
  proceed: (***ArgsOf<S, Sel>) -> ResolveResult<S, Sel>
}

impl<S, Sel: Selector> Invocation<S, Sel> {
  const selector -> Selector { Sel }                       // reified static value, not stored
  proceed() -> ResolveResult<S, Sel> { proceed(***arguments) }
  message -> Message { Message(selector: Sel, arguments: arguments.erase()) }
}
```

How the parts fit together:

- **Typing `Sel`.** `Sel` has the singleton type `Exact(Sel)`, so `match Sel { #render(_, debug) => … }` refines `ArgsOf`/`ResolveResult` in that arm through TYPE001's GADT machinery.
- **Invariance.** `Invocation` is invariant in both `S` and `Sel`, because `ArgsOf` appears in both argument and result position of `proceed`.
- **What `data` permits here.** `data` permits a closure component: it is shallowly immutable and has no allocation identity. But `Invocation` is **not `structural`**, so it can't be a type argument and has no static equality.
- **Precedent.** The interceptor is an effect handler with one operation per selector, and `proceed` corresponds to `resume`.

### 4.3 Capabilities

`Readonly<S>` and similar operators are **static views**. Telos has reified types and `perform`, so a static view doesn't stop dynamic access. Enforcement is a separate runtime operation:

```telos
Capability.attenuate<P>(_ value: S) -> P where Surface<S> <: P
```

It synthesizes a proxy class whose surface is `Exact<P>`. Anything outside `P`, including `perform`, reaches the proxy's ordinary dNU and raises. That's a genuine miss, so the invariant holds. This is the object-capability membrane pattern from E, Caja and JS membranes, and keeping _view_ separate from _attenuation_ is its main lesson.

### 4.4 What dNU still does

```telos
// object.telos, revised
native doesNotUnderstand(_ message: Message) -> Never
```

The parameter changes from `Dynamic` to `Message`, and `Message` becomes `data` (§5). The default result is `Never`, which matches the native primitive's real signature (`types = "(Message) -> Never"`). An override may declare a different result type, but **the override never adds to `Surface`**. A static send of an undeclared selector is a type error even when the receiver's class overrides dNU. Dynamic code (`Dynamic` receivers, `perform`) keeps today's behavior, so `Tuple`'s dNU override, the module dNU and the existing fixtures are unaffected. This is the clean split. _Typed_ behavior flows through surfaces and generated methods. _Untyped_ recovery from a real miss flows through dNU. The two never mix.

## 5. Reflection objects as `data`

|Today|Revised|
|---|---|
|`Message`: a 4-slot `InstanceObject` built by `VM::new_message` (`vm/send.rs:1507`)|`data Message { selector: Selector, arguments: LabeledPack<Dynamic> }`. For Setter and SubscriptSet, the assigned value travels as `assigned: Option<Dynamic>`, because it is not a slot. `name` and `labels` become getters derived from `selector`.|
|`Selector`, `SelectorPattern` native classes|`structural data` (§2)|
|`TypingClasses`: about 30 classes, including `TypingResult → TypingKnown/…` and `MemberLookupResult → …`|**Sum-shaped `data`.** `data TypingResult<T> { Known(_), Unknown(_), Invalid(_), Unavailable, Cancelled, BudgetExceeded(_), InternalFailure(_) }`, and likewise `TypeRelationResult` and `MemberLookupResult`. The class hierarchies there are closed sums in disguise.|
|`TypeDescriptor` hierarchy (empty `.telos` stubs; reified by `reify_type_form`)|`data TypeDescriptor { Applied(…), Union(…), Tuple(…), Record(…), Callable(…), Lambda(…), Special(…), SelfType(…), Protocol(_ surface: SurfaceDescriptor) }`. Behavior moves to `impl`.|
|`Method` / `Family` / `MethodFamily` / `BoundMethodFamily`|Stay native classes. They carry executable identity and bindings, and aren't values. They gain typed signatures: `Family<F>` over a protocol fragment, consistent with `TypeData::Family`.|

One cost needs watching. Reified `data` descriptors must stay cheap, because `reify_type_form` is called a lot. Since these values have no allocation identity, the VM can **intern** structural ones such as `Selector` and leaf descriptors, and build the others lazily.

## 6. Errors

### 6.1 Model

```telos
trait Error {
  message -> String
  cause -> Option<any Error> { None }
  native raise() -> Never                 // provided; `throw e` lowers to `e.raise()` (DIAG001)
}

data ParseError(line: Int, column: Int, reason: String)
impl Error for ParseError {
  message -> String { "\(line):\(column): \(reason)" }
}

data IoError {
  NotFound(_ path: Path)
  PermissionDenied(_ path: Path)
  Interrupted
}
impl Error for IoError { message -> String { … } }

data MessageNotUnderstood(message: Message, suggestions: List<Selector>)
impl Error for MessageNotUnderstood { … }
```

**Grouping without supertraits.** Today's class hierarchies map like this:

- **Closed families** become `data` sums: `IoError`, and `IndexingError { Index(…), Key(…), Slice(…), DuplicateKey(…) }` replacing `IndexError`/`KeyError`/`SliceError`/`DuplicateKeyError`.
- **Open groupings** that need to be caught become their own traits: catch by `on(NetworkError)`, and implement both `Error` and `NetworkError`. The relationship between the two can be stated with a `where Self |= Error` requirement on a conditional conformance, or simply not stated until supertraits are specified.

Supertraits are a reserved feature. This design works without them and doesn't block them.

### 6.2 The one existential: `any Tr`

`cause`, `catch` and heterogeneous error lists need "some value conforming to `Error`". I'd specify `any Tr` narrowly:

- **Formation.** `any Tr` is allowed only if `Tr` is _dispatchable_. That means no requirement uses `Self` in argument position, no associated types without defaults, and no class-side requirements. These are Rust's object-safety rules and Swift's `any P` restrictions. Both languages found that existentials over traits with `Self`-typed or associated-type requirements are unsound, or need opening machinery.
- **Representation.** The value plus its reified type. Method calls go through the **existing** runtime conformance environment (`trait_method_for_selection` in `vm/dispatch.rs`). No vtables are needed.
- **Introduction and elimination.** `v: E` with `E |= Tr` coerces implicitly to `any Tr`. Elimination is a method call, or the type test `is<E>` / `match` that opens back to a concrete `data` type.

That fills the reserved slot with the smallest sound definition. It doesn't add `dyn` syntax variants or a general existential calculus.

### 6.3 Raising, catching and `Result`

- **Unwind.** `RuntimeError::Raise { error, rendered, traceback, help }` stays the single unwind. The origin and traceback stay in it, _outside_ the `data` value. That preserves structural equality and follows ADR-0062's rule: what you reach through a selector belongs to the error, what is only rendered belongs to the traceback.
- **Catching.** `Block#on(_)(_)` matches through `TypeTest`: a concrete type (`on(ParseError)`), a trait (`on(Error)` or `on(NetworkError)`) using the runtime conformance environment, or an exact case (`on(IoError::NotFound(_))`) using exact-case types.
- **`Result<T, E>`** stays unconstrained. Error-specific operations are conditional: `unwrap() -> T where E |= Error` raises `e`; `Block#attempt() -> Result<T, any Error>`. That's consistent with DIAG001's planned surface. That plan also needs a case-name decision: the current declaration uses `Error`, DIAG001 plans `Err`. Pick `Err` before the trait named `Error` lands, so that the case `Result::Error` and the trait `Error` don't collide.

### 6.4 Migration

The floor admits `Error` as the raisable root (ADR-0031). Changing that root needs an ADR amendment:

1. Introduce `trait Error`.
2. Rename the native root class to `ErrorObject`, with `impl Error for ErrorObject`, so existing `is Error` subclasses keep compiling.
3. Move universe errors to `data` one module at a time.
4. Change `raise` to accept `any Error`.
5. Deprecate subclassing `ErrorObject`.

## 7. Surface operators as type members

```telos
// universe.reflection.surface
intrinsic type Lookup<S, Sel: Selector>: FieldLookup
intrinsic type Resolve<S, Sel: Selector>: FieldLookup
intrinsic type Pick<S, P: SelectorPattern>: Protocol
intrinsic type Omit<S, P: SelectorPattern>: Protocol
intrinsic type Merge<A, B>: Protocol             // conflicting entry → static error
intrinsic type Override<A, B>: Protocol          // B wins
intrinsic type MapEntries<S, F: Type -> Type>: Protocol   // F applied to each entry's callable type
intrinsic type Optional<S, P: SelectorPattern>: Protocol
intrinsic type Exact<S>: Protocol

type ArgsOf<S, Sel: Selector>          = …   // alias over Resolve
type ResolveResult<S, Sel: Selector>   = …
type Has<S, Sel: Selector>: Constraint = Lookup<S, Sel> != FieldLookup::Absent
type Readonly<S>                       = Omit<S, SelectorPattern.anyOfKind(Setter, SubscriptSet)>
type MapResults<S, F: Type -> Type>    = MapEntries<S, ResultMap<F>>
```

The core set is **intrinsic**, implemented over `RecordRowData` by the semantic layer and budgeted like `Lookup<K>`. The library set is **aliases**, which keeps them transparent for inference and implied bounds.

On an open surface, `Pick` and `Omit` act on the fixed entries and carry the tail as `RecordRowTail::Projection(Pick<ρ, P>)`. That form already exists in the tail enum, so no new tail form is needed.

`Has` is a constraint alias. If the constraint grammar strictly admits only `:`, `|=`, `<:` and `==`, it can be phrased as `Lookup<S, Sel> <: FieldLookup::Present`, using an exact-case supertype. Choose whichever the specification's constraint grammar accepts.

## 8. Implementation map

| Change                                           | Location                                                                                                                                         |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Key domain on the row kind; generic row fields   | `telos-semantic/src/types/kind.rs`, `row.rs`, `row_solver.rs`, `store.rs` (`TypeData::Record` gets a selector-domain twin, or `Protocol(RowId)`) |
| Protocol fragments on top of `Family`            | `TypeData::Family(FamilyTypeId)`. Needs a bounded investigation first.                                                                           |
| Singleton selectors                              | `TypeData::Exact(StaticValueId)`, with `Selector` registered as structural static data                                                           |
| `protocol` declaration and desugaring            | `telos-ast` (parser), `telos-semantic` (lowering to a transparent alias)                                                                         |
| `Surface`, `Lookup`, `Resolve`, operators        | `telos-semantic` intrinsic type members; artifact tables per module                                                                              |
| `forward` clause and stub synthesis              | `telos-semantic` (surface computation), `telos-core` compiler (method emission)                                                                  |
| Proxy class synthesis, `Invocation` construction | `telos-core/src/vm/send.rs` (next to `new_message`), a new `primitive/proxy.rs`                                                                  |
| `Message` as `data`; dNU signature               | `vm/send.rs:1507` (`new_message`), `primitive/object.rs:361`, `object.telos:76`                                                                  |
| Reified surfaces and `data` descriptors          | `telos-core/src/typing/reify.rs`, `universe/mod.rs` (`TypingClasses`)                                                                            |
| `any Tr`                                         | `telos-semantic` (formation and coercion), `vm/dispatch.rs:1411` (dispatch through the existing conformance environment)                         |
| Errors                                           | `packages/universe/src/errors/*`, `primitive/object.rs` (`MessageNotUnderstood` construction), ADR-0031 amendment                                |
| `class=` surface guard                           | the native implementation of `Object#class=(_)`                                                                                                  |

## 9. Specifications and decision records to write

1. **ADR: protocols are structural types, related by `<:`.** Amends the statement in `objects/traits.md` that there is no structural conformance by clarifying that traits stay nominal. Adds `docs/specs/objects/protocols.md`.
2. **ADR: forwarding and interception go through generated methods.** Reaffirms `DSP-DNU-ONLY-ON-MISS`, defines the `forward` clause, `Proxy.of` and `Capability.attenuate`. Adds `docs/specs/callables/forwarding.md`, filling the gap that research found reserved.
3. **Specification amendment for type rows.** Make `type.record-row.md` parametric over the key domain, and add selector-domain laws: routable entries, sacred selectors, exact versus rest-compatible.
4. **ADR: dispatchable existentials `any Tr`.** Fills the reserved trait-object slot narrowly.
5. **ADR: errors are `data` conforming to `trait Error`.** Amends ADR-0031 and ADR-0062, and rebases DIAG001.C1.P1.
6. **Specification amendment for typing reflection.** `TypingResult` and descriptors become `data` sums, and `typing.surface(of:from:)` is added.

## 10. Phases

1. **Phase 1: reflection as `data`.** Selector, Pattern, Message, and the `TypingResult` and descriptor sums. No semantic change, so the risk is low.
2. **Phase 2: generalized rows, `protocol`, `Surface`, `Lookup`/`Resolve`.** Duck-typed code gets static types. Everything after depends on this.
3. **Phase 3: `forward` clause.** The first routing path that doesn't use dNU. It replaces the proxy-by-dNU fixtures, keeping the old fixtures as dynamic regression tests.
4. **Phase 4: `Proxy.of`, `Interceptor`, `Invocation`, refinement by matching on the selector.**
5. **Phase 5: `any Tr`, then the error migration.** These can run in parallel with phases 3–4 once phase 1 is done.
6. **Phase 6: core surface operators, `Capability.attenuate`, typed `Family<F>`, protocol literals.**

## 11. Open decisions

1. **Which `TypeData` form protocols get.** A new `TypeData::Protocol(RowId)`, or protocols as a generalization of `TypeData::Family`? This depends on what `FamilyTypeId` encodes today. That's the one bounded investigation worth doing before phase 2.
2. **How `Has` is phrased** under the strict constraint grammar: a constraint-kind alias, or `<:` over an exact-case supertype of `FieldLookup`.
3. **`Result` case naming** (`Error` vs `Err`) must be settled before `trait Error` lands.
4. **Caching proxy classes.** Key them on (surface descriptor, viewing module), or on surface only, requiring modules to agree on accessibility? I recommend including the viewing module: access stays exact, and the cost is a few more synthesized classes.
5. **`forward` on generic `S`.** Generate stubs per reified instantiation at runtime, the same mechanism as `Proxy.of`, or require `S` to be statically known? I recommend per instantiation. It reuses the proxy machinery, and stays coherent with the static surface because both come from the same descriptors.
6. **Defaults for `any Tr` coercion.** Implicit at assignment and argument positions, as in Swift 5.6 or later, or always explicit? I recommend implicit, because the dispatchable restriction already keeps it sound.