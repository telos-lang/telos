Still mapping current Telos surfaces (family spec, records/rows, protocols). Few more targeted reads, then design.

# Typed surfaces: a structural upgrade for messages, interception, reflection and errors

I read only enough of `codex/proof-refinement-measure-integration` to anchor the design. Section 1 lists what I found. Everything after that is proposal.

## 1. Where Telos stands today

|Area|Current state|Reference|
|---|---|---|
|Selectors|`native class Selector is Object` with `base`, `kind`, `slots`. `SelectorPattern` has `matches(_ other: Dynamic) -> Bool`. Constructors take `Dynamic`.|`packages/universe/src/reflection/selector.telos:8`, `:49`|
|Messages|`native class Message is Object` with `selector -> Symbol`, `name`, `labels`, `args -> Dynamic`.|`reflection/message.telos:7`|
|dNU|Untyped: `doesNotUnderstand(_ msg: Dynamic) -> Dynamic`. Forwarding is `_target.perform(msg.selector, ***msg.args)`.|`telos-core/tests/fixtures/language/dispatch/dispatch_dnu_proxy_forwards.telos`|
|Families|`native primitive class Family is Function` (receiver, selector, pattern, `get`/`set` over `Dynamic`). `MethodFamily` and `BoundMethodFamily` are separate primitives.|`callable/family.telos`|
|Errors|`native class Error is Object` with mutable slots `_message`, `_kind`, `_cause`, `_displaced`, plus setters.|`errors/error.telos:10`; ADR-0062|
|Result|`native data Result<T, E> { Ok(_), Error(_) }`. `E` is unconstrained.|`result.telos:18`|
|Records and rows|Unordered rows keyed by `FieldKey = Symbol \| String \| Int \| Bool`. Optional rows `x?:`, open tails `...`, typed tails `**: T`, row binders `**R`. Closed targets never get implicit width subtyping. `Lookup<K>` returns `Required / Optional / Absent / Unknown`.|`docs/specs/typing/type/type.record-row.md` (T0700–T0721)|
|Typing reflection|`TypeDescriptor`, `RecordType`, `CallableType`, `CallableSignature`, `GenericSignature` and the rest are **empty `class` stubs**.|`reflection/typing/*.telos`|
|Categories|ADR-0080: anonymous structural products, `data`, `enum`, `class`, `trait`. `protocol` appears only in archived legacy code.|ADR-0080, ADR-0081|
|Dispatch|Selectors encode labels, arity and kind (ADR-0011), so one selector means exactly one method. Sacred selectors are inlined and guarded (ADR-0016). Module exports are selector-aware routes (ADR-0102).|ADR-0011, 0016, 0102|

Telos already has nearly all the pieces needed: reified types, static value parameters, the row machinery, label-encoded selectors and families. What's missing is **one concept that connects them**. Today the reflective layer (Selector, Message, Family, Error, the descriptors) is untyped `Dynamic`, mutable or empty, and sits outside the type system it is supposed to describe.

## 2. The core idea: a behavior type is a row of selectors

### 2.1 Proposal

Generalize the row substrate from "records over `FieldKey`" to **rows parameterized by key domain and value sort**. Then give every type a _surface_, a row keyed by `Selector` whose values are callable signatures:

```telos
// Conceptual sorts (specification level, not necessarily user syntax)
Row<K: KeyDomain, V: Sort>

type Record<R: Row<FieldKey, Type>>     // existing records, unchanged
type Protocol<R: Row<Selector, Route>>  // new: structural behavior types
```

A **protocol** is a structural behavior type. Its keys are selector values and its entries are routes. Telos's dispatch was always structural: a send is a selector lookup in a method dictionary. Until now the static types didn't say so. A protocol type is the static description of what dispatch already does. So structural conformance costs nothing at runtime. It is static checking plus, on request, a runtime check against reified descriptors.

ADR-0011 makes this especially clean. Labels, arity and kind are encoded in the selector, so **every row key maps to exactly one route**. No overload sets to resolve, no intersection-of-functions types. A row lookup has one answer.

### 2.2 Routes

I'd make the route sort minimal: a **callable type with attributes**, not a new sum type.

```telos
// A route is a callable signature: positional/labeled argument pack, result, attributes.
// `const` follows the covariant-attribute rule already settled for overriding.
#flush():             () -> Unit
#render(_, debug):    (Document, debug: Bool) -> String
#name:                () -> String          // getter: kind lives in the selector
#name=(_):            (String) -> Unit      // setter: kind lives in the selector
```

Your draft wrote `Route::Call((), ())`. Getter, setter, operator and subscript are already _selector kinds_ (ADR-0011), so a `Call`/`Get`/`Set` sum would store the same fact twice. `Route` should exist only as the name of the row's value sort and as a reflection `data` record: `data Route { selector: Selector, signature: CallableSignature }`. It shouldn't become a second classification of selectors.

### 2.3 `protocol` declarations

```telos
protocol MaybeFlush {
  flush()? -> Unit
}

protocol Renderer {
  render(_ doc: Document, debug: Bool) -> String
  const name -> String
}
```

These desugar transparently, as aliases:

```telos
type MaybeFlush = Protocol<{ #flush()?: () -> Unit, ... }>
type Renderer   = Protocol<{
  #render(_, debug): (Document, debug: Bool) -> String,
  #name:             const () -> String,
  ...
}>
```

Three rules, all reused from the record laws:

1. **A protocol declaration is open by default.** The desugaring adds `...` explicitly. Width subtyping then follows from the existing open-tail law, and the record rule "no implicit width for closed targets" stays exactly as it is. A protocol states a _lower bound_ on behavior, so being open is the right default. `Exact<P>` closes the row when needed (section 6.3).
2. **Optional rows** (`flush()?`) reuse `Lookup → Optional(T)`. Calling one statically needs an optional send (`x.flush?()`) or a narrowing check (`if x responds #flush()`). This is the typed form of Smalltalk's `respondsTo:`.
3. **A protocol is transparent and structural.** Two protocols with the same rows are the same type, as with Go interfaces or TypeScript's structural interfaces. If you want nominal identity, coherence, associated types or default methods, use a `trait`.

### 2.4 How `trait` and `protocol` relate

||`trait`|`protocol`|
|---|---|---|
|Conformance|nominal, by `impl`|structural, by surface|
|Associated types and consts|yes|no (a row has no associated items)|
|Default methods|yes|no (it describes behavior and provides none)|
|Coherence and orphan rules|yes|none needed|
|Runtime check `x is P`|conformance-table lookup|row check against the reified surface|
|Projection|`Surface<Tr>` is a protocol|is its own surface|

The connecting law: if `T |= Tr`, then `Surface<T> <: Surface<Tr>`. The converse does not hold. This is the Rust-traits versus Go-interfaces split, but in one language, with one function, `Surface`, linking them.

## 3. Surfaces: every behavior type projects to a protocol

```telos
const fn Surface(_ t: Type) -> Type   // returns a Protocol type
```

What `Surface` returns for each kind of type:

- **`class` / `data` / `enum`:** the instance-side method dictionary, including inherited methods, as a **closed** row, plus a dNU tail (section 4).
- **`trait`:** its required and provided selectors, as an open row.
- **`protocol`:** itself.
- **A module:** its export table. ADR-0102 already treats exports as selector-aware routes, so a module's export surface is also a protocol. Typed module proxies and capabilities fall out of this.
- **Metaclass side:** `Surface<T.Class>` works the same way, because metaclasses are ordinary classes in dispatch.

Phases: at compile time, `Surface` is a `const fn` over type expressions, stuck on unknown types by the earlier rules. At runtime it reads the reified descriptor and returns a `data` value (`SurfaceDescriptor`). Coherence between the phases holds because both come from the same method tables that the compiler emits into the artifact.

**Sacred selectors are excluded from every surface** (ADR-0016): `==`, `class`, identity, and whatever else the inliner owns. They can't be intercepted, forwarded or removed. Without this rule, a proxy could break `==`, and with it the inliner's assumptions.

## 4. Typed `doesNotUnderstand`

### 4.1 The declaration contributes the surface's tail

```telos
class Forwarder<S> {
  let target: S

  doesNotUnderstand<Sel: Selector>(_ inv: Invocation<S, Sel>) -> ResultOf<S, Sel>
    where Sel in S
  {
    inv.forward(to: target)
  }
}
```

The static meaning is short. A typed dNU whose invocation names surface `S` makes the class's surface's tail equal to `S`, minus the selectors the class declares itself:

```text
Surface<Forwarder<S>> = Declared(Forwarder) ⊕ Omit<Surface<S>, keys(Declared(Forwarder))>
```

How a static send `p.render(doc, debug: true)` is checked:

1. Look for the selector among the declared methods. If found, use that route.
2. Otherwise look in the dNU tail `S`. If found, the send is typed by `RouteOf<S, #render(_, debug)>`.
3. Otherwise it's a static error. Today it would be a runtime DNU.

**The legacy form keeps working, and the new model explains it.** The untyped `doesNotUnderstand(_ msg: Message) -> Dynamic` contributes a **dynamic tail** `**: (...) -> Dynamic`. Every send is allowed and returns `Dynamic`, which is exactly how it behaves now. The fixtures `dispatch_dnu_proxy_forwards.telos` and `family_dnu_backed_callable.telos` keep their behavior, and typed dNU is a strict refinement of it.

### 4.2 Runtime meaning

On a miss, the VM builds an `Invocation` with these parts:

- the **reified selector value**, which binds `Sel`;
- the argument **pack**;
- a `proceed` closure. For dNU, `proceed` continues the miss, i.e. calls the superclass's dNU and in the end raises `MessageNotUnderstood`.

Sends that were checked statically need no runtime check. **Dynamic sends** (`perform`, `Dynamic` receivers) that reach a typed dNU pass through a _dynamic boundary_. The VM checks that `Sel` is in `S` and that the arguments conform to `ArgsOf<S, Sel>`, using reified types. On failure it raises `MessageNotUnderstood` or a `TypeError`. The empty `DynamicBoundary` stub in `reflection/typing/evidence.telos` was presumably meant for this; it now has a definite job.

## 5. Reflection objects as `data`

### 5.1 Selector and SelectorPattern

```telos
data Label {
  Positional          // `_`
  Named(_ name: Symbol)
}

data SelectorKind { Unary, Keyword, Getter, Setter, Operator, Subscript, Variadic }

data Selector {
  base: Symbol
  labels: List<Label>
  kind: SelectorKind
}

data SelectorPattern {
  base: BasePattern            // Exact(Symbol) | Any
  labels: LabelPattern         // Exact(List<Label>) | Prefix(List<Label>) | Any   — `...`
  kinds: Set<SelectorKind>     // e.g. setters only
}
```

- `Selector` is **structural static data**, which makes it legal as a static value parameter (`<Sel: Selector>`) by the rule settled earlier. It is interned, so equality is pointer equality and is consistent with compile-time equality. The encoder stays the single source of truth that ADR-0011 requires: `Selector` is the structured view of the encoded symbol, and `encode`/`decode` are a bijection.
- Literal forms: `#render(_, debug)` is a `Selector`, and `#render(...)` is a `SelectorPattern`. Patterns are predicates over keys, which is all the row operations in section 6 need.
- `matches` becomes `const matches(_ s: Selector) -> Bool`. It's typed, and it's `const`, so the type-level operators can use it.

### 5.2 Message and Invocation

```telos
/// Erased, untyped message: what legacy dNU and `perform` traffic in.
data Message {
  selector: Selector
  arguments: LabeledPack<Dynamic>
}

/// Typed invocation of selector `Sel` against surface `S`.
data Invocation<S, Sel: Selector> where Sel in S {
  arguments: ArgsOf<S, Sel>                          // a typed pack
  proceed: (***ArgsOf<S, Sel>) -> ResultOf<S, Sel>
}

impl<S, Sel: Selector> Invocation<S, Sel> {
  const selector -> Selector { Sel }                 // reified static parameter
  message -> Message { Message(Sel, arguments.erase()) }
  forward(to target: S) -> ResultOf<S, Sel> { target.perform(Sel, ***arguments) }
  proceed() -> ResultOf<S, Sel> { proceed(***arguments) }
}
```

Corrections to your draft:

- **`selector` is not a field.** It's determined by the type parameter `Sel`, and storing it again could disagree with the type. Read it from the reified `Sel`.
- **`proceed` is typed by spreading the argument pack** (`***ArgsOf<S, Sel>`), not by `(...)`. Telos already has pack spreading (`***msg.args`). With an untyped `(...)` you couldn't proceed with modified arguments safely.
- **`Invocation` is invariant in `S` and in `Sel`.** `proceed` puts `ArgsOf` in both argument and result position, so neither parameter can safely vary.
- **The relationship to `Message`:** `Message` is the erased existential, i.e. ∃ S, Sel. `Invocation<S, Sel>` with its types forgotten. `erase()` and a checked `Message.typed<S>() -> Option<∃Sel. Invocation<S, Sel>>` move between the two.
- **`data` holding a closure** (`proceed`) is fine for an immutable value product. But it means `Invocation` is _not structural static data_: it can't be a type argument and has no structural equality. Mark it `data` without `structural`.

### 5.3 Refining the selector by matching

This is what makes the generic form usable. A `match` on the static value parameter `Sel` **refines** `Sel` to the literal inside each arm. That is GADT-style type refinement on value equality, the same idea as the ADT/GADT work in `docs/implementation/TYPE001-adt-gadt`.

```telos
around<Sel: Selector>(_ inv: Invocation<S, Sel>) -> ResultOf<S, Sel> where Sel in S {
  match Sel {
    #render(_, debug) => {
      // Here Sel == #render(_, debug), so arguments: (Document, debug: Bool)
      if inv.arguments.debug { log("render \(inv.arguments.0)") }
      inv.proceed()
    }
    _ => inv.proceed()
  }
}
```

The `match` runs on the reified `Sel` at runtime. Statically, each arm gets the equation `Sel == literal`, so `ArgsOf<S, Sel>` and `ResultOf<S, Sel>` reduce. When `S` is a type variable, the earlier stuck-term rules apply: the arm checks under `ArgsOf<S, #render(_, debug)>` left symbolic, and that's enough to call `proceed`.

## 6. Interception, operators and capabilities

### 6.1 Interceptors and proxies

```telos
trait Interceptor<S> {
  around<Sel: Selector>(_ inv: Invocation<S, Sel>) -> ResultOf<S, Sel> where Sel in S
}

native class Proxy {
  Self.of<S, I>(_ target: S, via interceptor: I) -> S where I |= Interceptor<S>
}
```

`around` is rank-2: an implementation must handle **every** selector in `S`. It either treats them uniformly (log, then `proceed`) or matches on `Sel` as in 5.3. That matches the effect-handler literature. The interceptor is a handler with one clause per operation, and `proceed` plays the role of `resume`, as in Koka and Eff.

**Interception works on wrapper objects only; it never patches methods in place.** `Proxy.of` returns a new object with an empty method dictionary and a typed dNU that sends every selector in `S` through `around`, with `proceed` bound to the target's real method. Rejecting class-level `:around` methods and global method wrapping protects three things already decided:

- **inline caches:** existing receivers never change behavior;
- **const snapshots:** compile-time results can't be invalidated, which was the earlier rule that const methods are replaced only by const methods;
- **sacred selectors.**

The result is typed `S`, which only makes sense if `S` is a **structural** surface, since a proxy is not a subclass of the target's class. That is why protocols must come first in the migration order.

Identity: `Proxy.of(t, via: i) == t` is false, and sacred identity selectors are never intercepted. A transparent "membrane identity" is deliberately left out.

### 6.2 Surface operators: a small core plus a library

Every operator is a `const fn` over `Type`, using the earlier reification proposal. Each one applies `Surface<_>` to its argument implicitly, so `Pick<Box, …>` means `Pick<Surface<Box>, …>`.

|Layer|Operator|Meaning|
|---|---|---|
|**Core** (compiler primitives on rows)|`Lookup<S, Sel>`|returns `Required(Route) \| Optional(Route) \| Absent \| Unknown` (reusing `FieldLookup`)|
||`Pick<S, P>` / `Omit<S, P>`|keep or drop the rows whose key matches pattern `P`|
||`Merge<S1, S2>`|union; conflicting routes for one key are a static error|
||`Override<S, R>`|union where `R` wins on conflicts|
||`MapRoutes<S, F>`|apply a `const fn (Route) -> Route` to every row|
||`Optional<S, P>`|mark the matching rows optional|
||`Exact<S>`|close the tail|
|**Library** (`universe.reflection.surface`, defined in terms of the core)|`RouteOf`, `ArgsOf`, `ResultOf`, `Has`|projections of `Lookup`|
||`Sel in S`|`type In<Sel: Selector, S>: Constraint = Has<S, Sel>` (a constraint alias, so implied bounds work)|
||`Readonly<S>`|`Omit<S, SelectorPattern.setters>`|
||`MapResults<S, F>` / `MapArguments<S, F>`|`MapRoutes` with result-only or argument-only maps|
||`Async<S>`|`MapResults<S, Task>`, whatever the concurrency library's deferred-result type is|
||`Remove<S, Sel>`|`Omit` with an exact pattern (alias)|

How the operators behave on an **open** surface: `Pick` and `Omit` act on the fixed rows, and the result stays open. A tail `...` means "other methods may exist", not "other methods are required", so filtering a lower bound gives a lower bound. Where precision matters, the tail is carried as a stuck term (`Pick<ρ, P>`), using the stuck-term rules from the earlier proposal. Inference never solves through these operators.

### 6.3 Static views versus runtime capabilities

`Readonly<S>` as a type is a **static view**. With width subtyping and the open tail, it already blocks static setter calls. But anyone holding the underlying object can still `perform` a setter, or cast back to `S`, because reified types make that cast real. Capability security needs **runtime attenuation**, as in E, Caja and JS membranes:

```telos
let ro: Readonly<Account> = Capability.attenuate<Readonly<Account>>(account)
```

`attenuate<P>` builds a proxy whose surface is `Exact<P>`. Every send outside `P` raises, including dynamic `perform`. So `Readonly<S>` restricts the type, and `attenuate` enforces the restriction at runtime. Mixing the two up is the most common mistake in typed-proxy designs, so the library should present them as two separate operations.

### 6.4 Families as protocol fragments, and protocol values

A bound family is a value carrying the routes of a pattern-picked fragment:

```telos
let f = &box.render...        // type: Family<Pick<Surface<Box>, #render(...)>>
f(doc)                        // dispatches #render(_)
f(doc, debug: true)           // dispatches #render(_, debug)
```

Typing `Family<F>`, where `F` is a protocol fragment, replaces today's `Dynamic`-typed `get`/`set`. A call with a given argument shape picks the unique row whose selector matches that shape (ADR-0011 guarantees uniqueness), so the call's result type is that row's result type.

Seen as a value, a family is a **record of bound callables keyed by selector**. The same representation, created directly, gives **protocol literals**, so you can build objects structurally:

```telos
let sink: MaybeFlush = MaybeFlush {
  flush() { buffer.drain() }
}

let proto = Renderer { render(_ d, debug) { … }; name { "plain" } }
let derived = Override<Renderer, { #name: () -> String }> (proto) { name { "fancy" } }
```

A **typed prototype** is then `Merge` or `Override` of protocol values, plus a delegation tail. That's the "typed prototypes for free" in your list, without a new object model. These are still ordinary objects whose dispatch table is generated from the record. They are not records pretending to be objects, so ADR-0081's transparent records stay as they are.

## 7. Errors as `data` with a `trait`

### 7.1 Model

```telos
trait Error {
  message -> String
  cause -> Option<AnyError> { None }        // default
}

type AnyError = any Error                  // existential: some E |= Error, reified

data ParseError {
	line: Int,
	column: Int,
	reason: String
}
impl Error for ParseError {
	message -> String { "\(line):\(column): \(reason)" } }

data IoError {
  NotFound(_ path: Path)
  PermissionDenied(_ path: Path)
  Interrupted
}
impl Error for IoError { … }

trait NetworkError: Error {}                 // refinement replaces "abstract base class"
```

Throwing and catching:

- `throw e` requires `e: E` where `E |= Error`.
- `catch e: IoError` and `catch e: NetworkError` match on the reified type or trait conformance, so **hierarchical catching keeps working through trait refinement** instead of class inheritance.

### 7.2 Why no slot-less abstract base class

What you described, an abstract base with no slots and only requirements, _is_ a trait with default methods. A sixth declaration category, or `data` inheritance, would bring back what ADR-0080 removed: nominal subtyping between transparent products, which conflicts with structural equality and exhaustive matching. Hierarchies go through traits, closed families through `data` cases. Nothing is lost.

### 7.3 Origin and traceback stay out of the value

A `data` value has structural equality, so a traceback or origin can't be a field without breaking equality, hashing and static data. ADR-0062's own rule decides it: what the user reaches through a selector belongs to the error (`cause`); what is only rendered belongs to the traceback. So `throw` puts the value in a runtime **raise envelope** (`Raised<E> { error: E, origin: Origin, trace }`) owned by the VM. `catch e` binds `e: E`, and `catch e, raised` can bind the envelope when wanted. The current `_displaced` and `_kind` slots go away: `kind` becomes the error's type or case, and displacement becomes envelope metadata.

### 7.4 `Result<T, E>`

**Keep `Result<T, E>` unconstrained**, as Rust and Swift's `Result` do. Plenty of legitimate failure values aren't errors: parse alternatives, `Result<T, Never>`, validation accumulators. Put the constraint where an error's _meaning_ is used:

- `get() -> T where E |= Error` (throws `E`)
- `?`-propagation into throwing code `where E |= Error`
- `context(_ msg) -> Result<T, Contextual<E>> where E |= Error`

That way the constraint applies exactly where the semantics need it.

## 8. Compiler and runtime work

|#|Change|Layer|Note|
|---|---|---|---|
|C1|Make rows generic over key domain and value sort; state T0700–T0721 once, parametrically|type system, spec|records unchanged; protocol rows instantiate the same laws|
|C2|Selector and pattern literals as structural static data; encode/decode as a bijection|AST, semantic, VM|one encoder (ADR-0011)|
|C3|`protocol` declarations desugared to transparent aliases|AST, semantic|adds `...`; optional rows|
|C4|`Surface` as a `const fn`, plus surface tables emitted into the artifact|semantic, artifact|sacred selectors excluded|
|C5|Structural conformance check: width, argument contravariance, result covariance, optional rows, `const` covariance|type checker|reuses the record-tail relation|
|C6|Typed dNU recognized; its tail contributed to `Surface`; legacy dNU gives a dynamic tail|checker, VM|strict refinement|
|C7|Refinement of static value parameters in `match`|checker|builds on TYPE001 GADT refinement|
|C8|Runtime building of `Invocation`, dynamic boundary checks, native `Proxy`|VM|no method patching|
|C9|Core surface operators as compiler-known `const fn`s|semantic|library operators in `.telos`|
|C10|Raise envelope; `throw` and `catch` over `E \|= Error`|VM, semantic|follows ADR-0062|

What does **not** change: method lookup (still one probe per selector), inline caches, and the record and tuple laws. ADR-0081 stays as written.

## 9. Standard library changes

|Module|Before|After|
|---|---|---|
|`universe.reflection.selector`|`native class Selector/SelectorPattern` over `Dynamic`|`data Selector`, `data SelectorPattern`, `Label`, `SelectorKind`, typed `const matches`|
|`universe.reflection.message`|`native class Message`|`data Message`, `data Invocation<S, Sel>`|
|`universe.reflection.surface` (new)|—|`Surface`, `Route`, `SurfaceDescriptor`, library operators, `In`|
|`universe.reflection.typing.*`|empty `class` stubs|`data` descriptors (`TypeDescriptor` cases, `CallableSignature`, `GenericSignature`), the reified views of types|
|`universe.callable.family`|`Family is Function` over `Dynamic`|`Family<F>` typed by its fragment; `MethodFamily` becomes `Surface` plus `Pick`|
|`universe.errors.*`|`class Error` with mutable slots|`trait Error`, `AnyError`, existing errors moved to `data`, `Raised<E>` envelope|
|`universe.capability` (new, small)|—|`Proxy.of`, `Capability.attenuate`, `Exact`|

## 10. Migration order

Each phase ships on its own and keeps the language consistent:

1. **Phase A: data reflection.** Selector, SelectorPattern and Message as `data`. Fill in the typing descriptors as `data`. Behavior doesn't change; types get more precise.
2. **Phase B: rows generalized, plus `protocol` (C1, C3, C5).** Structural typing of duck-typed code. Every later phase depends on this.
3. **Phase C: `Surface` and the core operators (C4, C9).** Reflection becomes reified and typed.
4. **Phase D: typed dNU, `Invocation`, refinement (C6–C8).** Typed forwarding. Legacy dNU keeps working.
5. **Phase E: `Proxy`, `Interceptor`, `attenuate`.** Interception and capabilities.
6. **Phase F: errors.** Can run alongside B–E: it needs only traits and existentials.
7. **Phase G: typed families and protocol literals.** Needs C and D.

## 11. Open decisions

1. **Existential syntax.** `Any<Error>` (shown above) versus `some Error`/`any Error` (Swift). Settle it once, because `AnyError`, `Message.typed` and catch clauses all use it.
2. **Protocol requirements with associated types.** I recommend not allowing them. A protocol is a pure row; anything needing associated types is a trait. That keeps protocols first-order and `Surface` total.
3. **`Merge` conflicts.** A static error (shown above), or require an explicit `Override`? I recommend the error. Silently choosing a winner is how proxies break.
4. **Setter and getter pairs.** Should `Readonly` also make _fields_ read-only through the pair `name`/`name=(_)`, or just omit setter selectors? Omitting is simpler and correct, because the selector kind already identifies setters.
5. **Interning scope for `Selector`.** One global interning table, shared by the compiler artifact and the VM. That's needed so static and runtime equality agree. It's the same question as descriptor interning in the earlier proposal.
6. **Throwing from `Interceptor.around`.** Should a route's attributes say whether it throws, so that `Async`/`MapResults` can also map error types? I recommend deferring this until Telos has an effect story for `throws(E)`. Until then `around` may raise anything, and that's documented.

This design adds one declaration form (`protocol`), one compiler concept (rows generic over keys and values), and a handful of compiler-known functions (`Surface` and the core operators). Everything else (dNU, interception, proxies, capabilities, families, prototypes, typed reflection) is library code on top of those. That is the clean, low-complexity version of the upgrade you described.