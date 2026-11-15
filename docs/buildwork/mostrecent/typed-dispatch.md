
# Typed calls, messages, invocation, and interception

**Status:** Proposed amendment  
**Scope:** Call shapes, call keys, caller-site messages, typed reflective sending, terminal dispatch misses, invocation capabilities, interception, transformers, and their runtime representation.  
**Builds on:** selectors, surfaces and protocols, route sets, reified types, typed dispatch, methods, errors, final members, and reflection authority.

This specification establishes one typed model for describing a call at progressively stronger levels of evidence:

```text
Message<TSel, A, R>
    a receiver-independent caller contract

CallKey<S, Sel, G, A>
    proof that an exact call is valid against S

Invocation<S, Site, Arm>
    a live intercepted call preserving both
    the caller's call key and the selected arm

Proceed<S, Arm>
    capability to resume the represented operation
    against the wrapped target
```

These abstractions are related, but they are not interchangeable.

A `Message` does not prove that any receiver accepts the represented operation. A `CallKey` does. An `Invocation` additionally proves which interceptable arm was selected for the actual evaluated arguments.

---

## 1. Exact selectors

A `Selector` denotes one exact operation sent by a caller.

Rest syntax belongs to declaration routes, not selector identity. Therefore:

```telos
#render(_)
#render(_, debug)
#value
#value=(_)
#[_]
#[_]=(_)
```

are exact selectors, while forms such as a rest-capable declaration:

```telos
render(*documents: Document)
```

do not introduce a rest-valued selector.

The call:

```telos
receiver.render(a, b)
```

has exact selector:

```telos
#render(_,_)
```

even if it is ultimately handled by a rest declaration.

Selectors are structural static data. A static selector parameter:

```telos
<Sel: Selector>
```

is a `Selector` value in executable code and denotes the singleton type of that selector when used in type position.

Consequently:

```telos
#render(_)
```

in type position denotes the singleton selector type whose only value is that exact selector.

### Normative rules

- **CALL-SELECTOR-EXACT.** Every call site, call key, and exact typed message refers to the concrete selector sent by the caller.
- **CALL-SELECTOR-NO-REST.** Rest declaration shape never replaces the caller's exact selector.
- **CALL-SELECTOR-SINGLETON.** An exact static selector used as a type denotes its singleton type.
- **CALL-SELECTOR-STABLE.** Route selection, rest resolution, interception, forwarding, and reflected dispatch never rewrite the caller selector.

---

# 2. Call shapes

A monomorphic callable route exposes its complete argument pack and result through `CallShape`:

```telos
intrinsic trait CallShape {
  type Arguments: CompletePack<Type>
  type Result
}
```

The argument pack contains every semantically supplied argument in slot order.

Examples:

| Operation | Arguments |
|---|---|
| `name -> String` | `Pack<>` |
| `name=(_ value: String) -> Unit` | `Pack<String>` |
| `render(_ doc: Document, debug: Bool) -> Image` | `Pack<Document, debug: Bool>` |
| `[_ index: Int] -> T` | `Pack<Int>` |
| `[_ index: Int] = (_ value: T) -> Unit` | `Pack<Int, T>` |

The assigned value of a setter or subscript setter is part of the argument pack even though it is not a selector slot.

Packs are immutable and covariant component-wise. Every complete pack is a subtype of:

```telos
Pack<***: Any>
```

---

# 3. Surface applicability

The compiler derives the surface relationships used to prove calls:

```telos
intrinsic trait Responds<Sel: Selector> {
  type Route
}

intrinsic trait Understands<Sel: Selector> {
  type Route
}

intrinsic trait Accepts<
  Sel: Selector,
  G: PositionalPack<Type>,
> {
  type Route
}

intrinsic trait Applies<
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
> {
  type Route |= CallShape
}
```

Their roles are distinct.

`Responds<Sel>` performs exact surface lookup.

`Understands<Sel>` performs exact lookup followed, on exact miss, by compatible symbolic-rest resolution.

`Accepts<Sel,G>` instantiates the route associated with `Sel` at generic arguments `G`.

`Applies<Sel,G,A>` proves that the instantiated route covers the complete caller pack `A`.

For a multi-arm route, applicability includes the route-set coverage proof. The result is the route-set result associated with that covered argument region:

```telos
type RouteFor<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
> = <S as Applies<Sel, G, A>>::Route

type ResultFor<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
> = RouteFor<S, Sel, G, A>::Result
```

Expected result types never participate in generic inference or route-arm selection.

---

# 4. Call keys

A call key is a receiver-relative proof object at the type level.

```telos
/// Exact instantiated call against S.
///
/// Well-formed only when:
///
///   S |= Applies<Sel, G, A>
///
intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
>
```

`Sel` is an exact static selector value.

`G` is the fixed generic argument pack for the route. It is `()` for a monomorphic route.

`A` is the call pack for which applicability is proved.

The compiler derives:

```telos
intrinsic trait Call<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>

  type Pack: CompletePack<Type>
  type Arguments: CompletePack<Type>     // == Pack

  type Result
}
```

For:

```telos
C = CallKey<S, Sel, G, A>
```

the following equations hold:

```text
C::Sel       == Sel
C::Generics  == G
C::Pack      == A
C::Arguments == A
C::Result    == ResultFor<S, Sel, G, A>
```

### 4.1 Call keys are not messages

A call key proves:

> This exact operation, generic instantiation, and argument region is valid against `S`.

A message proves no such thing.

For example, a terminal Dynamic miss still has a meaningful message even though:

```text
receiver |= Applies<Sel, G, A>
```

is false or cannot even be formed.

Therefore a `Message` MUST NOT be represented merely as a reified `CallKey`.

### 4.2 Uniqueness

For every tuple:

```text
(S, Sel, G, A)
```

for which:

```telos
S |= Applies<Sel, G, A>
```

holds, exactly one semantic `CallKey<S,Sel,G,A>` exists.

No user implementation can manufacture `Call<S>` evidence.

### 4.3 Arm keys

When a route set selects a concrete declared arm, the runtime may represent that arm using a call key whose `A` is the instantiated declared argument pack of that arm.

Thus the caller-site key and selected-arm key can differ:

```text
Site::Arguments != Arm::Arguments
```

No subtype relation between those two packs is required.

For example, a caller may supply a statically narrow `Dog` to an arm declared over `Animal`, while another call through a broad static type may dynamically select a narrower arm.

The actual evaluated argument values satisfy both the caller contract and the selected arm's entry contract.

---

# 5. Interceptable call keys

The compiler derives a refinement for call keys whose selected behavior may legally reach an interceptor:

```telos
intrinsic trait Intercepted<S> |= Call<S> {}
```

There are no user implementations.

An effective final route does not produce an intercepted invocation.

Sacred selectors do not produce intercepted invocations.

Compiler-owned operations with no ordinary routable surface entry likewise do not produce intercepted invocations.

`Intercepted<S>` describes keys that are eligible to reach a handler. It does not promise that a particular call is intercepted in every runtime world.

---

# 6. Typed messages

A `Message` is a receiver-independent representation of a send.

Unlike `CallKey`, it carries no proof that any receiver understands or accepts the operation.

Its generic indices describe the caller contract:

```telos
/// Receiver-independent representation of a send.
///
/// TSel is the static type of the selector value.
/// A is the caller argument-pack contract.
/// R is the result contract carried by this message.
///
/// Covariant in TSel, A and R.
intrinsic data Message<
  TSel: Type,
  A: CompletePack<Type>,
  R,
> internal(
  selector: TSel,
  typeArguments: PositionalPack<TypeDescriptor>,
  arguments: A,
)
  where TSel <: Selector
```

The distinction between `TSel` and the call-key parameter `Sel` is intentional.

A call key always identifies one exact selector and therefore uses:

```telos
Sel: Selector
```

as a static value parameter.

A message may originate from either an exact statically known selector or a runtime selector. It therefore uses a **selector type**:

```telos
TSel <: Selector
```

This permits both:

```telos
Message<#render(_), Pack<Document>, Image>
```

where the first argument denotes the singleton type of `#render(_)`, and:

```telos
Message<Selector, Pack<***: Any>, Any>
```

where the selector is known only dynamically.

---

# 7. Exact and broad messages

An exact typed message has a singleton selector index:

```telos
Message<
  #render(_, debug),
  Pack<Document, debug: Bool>,
  Image,
>
```

Its selector getter consequently has the singleton result type:

```telos
message.selector -> #render(_, debug)
```

A runtime-selected message may instead have:

```telos
Message<
  Selector,
  Pack<Document>,
  Any,
>
```

and:

```telos
message.selector -> Selector
```

### Normative rules

- **MSG-SELECTOR-TYPED.** The selector participates in the generic type of `Message`.
- **MSG-SELECTOR-VALUE-AGREES.** `Message<TSel,A,R>.selector` has type `TSel`; the stored selector can never disagree with the selector index.
- **MSG-SELECTOR-EXACT-WHEN-KNOWN.** A VM-built message whose initiating operation has a statically exact selector uses that selector's singleton type as `TSel`.
- **MSG-SELECTOR-BROAD.** A message constructed from a runtime `Selector` may use `Selector` itself as `TSel`.
- **MSG-REST-EXACT.** A message always carries the exact operation selector, never a rest declaration marker.

---

# 8. Message covariance and `AnyMessage`

`Message` is covariant in all three generic indices:

```text
Sel1 <: Sel2
A1   <: A2
R1   <: R2

--------------------------------

Message<Sel1,A1,R1> <: Message<Sel2,A2,R2>
```

This is sound because messages are immutable and none of the three indices is consumed through a mutable operation.

The fully erased static view is:

```telos
type AnyMessage =
  Message<
    Selector,
    Pack<***: Any>,
    Any,
  >
```

Therefore:

```telos
Message<
  #render(_),
  Pack<Document>,
  Image,
>
```

is a subtype of `AnyMessage`.

Upcasting to `AnyMessage` loses static precision only. If the underlying value was constructed with an exact reified specialization, its exact specialization remains recoverable through ordinary reified-type machinery.

A message originally constructed as:

```telos
Message<Selector, A, R>
```

does not retroactively acquire a singleton selector index merely because its runtime selector value is known.

### `AnyMessage`

`AnyMessage` is appropriate when code needs to retain, report, queue, or inspect arbitrary sends without preserving their generic type precision.

For example:

```telos
data MessageNotUnderstood(
  receiver: Any,
  sent: AnyMessage,
)
```

The contained message still exposes:

```telos
sent.selector
sent.argumentTypes
sent.expects
sent.typeArguments
```

and `sendTo` returns `Any` through the erased view.

---

# 9. Message result contract

`R` is the result contract carried by the represented send.

For a statically proven or selecting call, `R` is the computed static result of that call:

```telos
ResultFor<S, Sel, G, A>
```

before unrelated outer-expression subsumption.

For a Dynamic send, where no static route result exists, `R` is the result type required at the Dynamic-to-typed boundary. It is `Any` when no typed context constrains the result.

For `Message.of`, `R` is inferred from the expected type of the message construction and defaults to `Any` when unconstrained.

This distinction prevents an unrelated outer annotation from changing the typed semantics of an intercepted proven call while still giving Dynamic dispatch a concrete result boundary.

### Rule

- **MSG-RESULT-CONTRACT.** `R` describes what the represented send promises to produce to its typed consumer; it never participates in route selection.

---

# 10. Message API

```telos
impl<
  TSel: Type,
  A: CompletePack<Type>,
  R,
> Message<TSel, A, R>
  where TSel <: Selector
{
  /// Only source-visible construction path.
  native Self.of(
    _ selector: TSel,
    ***arguments: A,
  ) -> Result<Message<TSel, A, R>, ArgumentError>

  /// Caller-static argument types in value/slot order.
  native argumentTypes -> PositionalPack<TypeDescriptor>

  /// Reified message result contract.
  native expects -> TypeDescriptor

  /// Assigned value for setters and subscript setters.
  native assigned -> Option<Any>

  /// Checked reinterpretation of the arguments as B.
  native decode<B: CompletePack<Type>>()
    -> Result<B, TypeError>

  /// Performs the represented send through the Dynamic boundary.
  native sendTo(_ receiver: Any) -> R
}
```

---

# 11. `Message.of`

`Message.of` is the only ordinary source-level constructor.

For:

```telos
let m = Message.of(#render(_), document)
```

selector-literal inference may produce:

```telos
Message<
  #render(_),
  Pack<Document>,
  Any,
>
```

when no result context constrains `R`.

A contextual result can refine `R`:

```telos
let m: Message<#render(_), Pack<Document>, Image> =
  Message.of(#render(_), document).get()
```

For a runtime selector:

```telos
let selector: Selector = computeSelector()

let m =
  Message.of(selector, document).get()
```

the selector index is broad:

```telos
Message<
  Selector,
  Pack<Document>,
  Any,
>
```

### Shape checking

`Message.of` verifies that `arguments` structurally match `selector`.

A mismatch raises through the returned:

```telos
ArgumentError
```

For an exact static selector and statically known argument shape, the checker should diagnose a provable mismatch before execution.

The API nevertheless remains `Result` because the selector may be runtime data.

### Generic state

A source-created message has:

```text
typeArguments = empty
```

because `Message.of` does not resolve the message against a destination surface.

It therefore cannot claim that route generics have already been fixed.

---

# 12. Message generic arguments

`typeArguments` records generic arguments already fixed for the represented operation.

It does **not** mean merely:

> generic arguments that happened to be statically visible at the original source expression.

The states are:

| Origin | `typeArguments` |
|---|---|
| statically typed generic send | fixed `G` |
| successfully resolved intercepted generic send | fixed `G` |
| monomorphic operation | empty |
| direct Dynamic selector miss with no resolved route | empty |
| `Message.of` | empty |
| re-send of an existing message | preserved |

A nonempty pack is authoritative fixed `G`.

An empty pack means that a future generic destination may infer `G`.

A selected arm never rewrites an already-fixed `G`.

### Rule

- **MSG-G-STATE.** Message generic state records already-fixed route generics; it is not selected or changed by arm narrowing.

---

# 13. Message argument typing

`A` describes the caller's argument contract.

It does not select a runtime route arm.

Runtime route selection uses the exact reified types of the argument values.

For example, a message may have:

```telos
Message<
  #visit(_),
  Pack<Animal>,
  Result,
>
```

while the actual contained argument is a `Dog`.

A destination route set may therefore select a `Dog` arm.

The message remains:

```telos
Message<#visit(_), Pack<Animal>, Result>
```

because runtime specialization does not rewrite caller-static argument information.

`argumentTypes` is derived from the reified `A`.

Labels are not redundantly encoded there. Slot and label identity remains in `selector.slots`.

### Rules

- **MSG-CALLER-ARGUMENTS.** `A` is caller contract, not selected-arm identity.
- **MSG-ARM-NO-REWRITE.** Runtime arm selection never rewrites `TSel`, `A`, or `R`.
- **MSG-ARGUMENT-TYPE-VECTOR.** `argumentTypes` is derived from `A`; selector slots remain the authority for argument shape.
- **MSG-ASSIGNED-IN-PACK.** Setter assignment values remain in `A`; `assigned` is a derived view.

---

# 14. `Message.sendTo`

`sendTo` performs a Dynamic boundary send.

Conceptually:

```text
message
  ↓
selector value
  ↓
receiver effective entry
  ↓
generic instantiation
  ↓
entry/arm selection using actual reified argument types
  ↓
invoke
  ↓
check result against R
```

If `typeArguments` is nonempty, that `G` is fixed.

If it is empty and the destination entry is generic, the Dynamic generic-inference service determines one `G` before arm selection.

`A` does not determine which arm runs.

`R` does not determine which arm runs.

The result crossing back into typed code is checked against reified `R`.

A result mismatch raises:

```telos
TypeError(
  expected: TypeDescriptor.reflect<R>(),
  actual: TypeDescriptor.of(result),
  site: TypeCheckSite::Result(message.selector),
)
```

An entry that exists but has no admissible route arm raises the route-set `TypeError`.

A selector absent from the destination surface reaches the terminal dispatch-miss path.

---

# 15. Typed reflective `perform`

Typed reflective sending is expressed through call-key inference:

```telos
impl Any {
  perform<C>(
    _ selector: C::Sel,
    ***arguments: C::Arguments,
  ) -> C::Result
    where C |= Call<Self>
}
```

The compiler infers `C` from:

```text
receiver surface
exact selector
generic arguments
caller argument pack
```

using the same rules as an ordinary static send.

The expected result type does not select `C`, infer `G`, or choose an arm. It may only reject the completed result by ordinary contextual typing.

For example:

```telos
renderer.perform(#render(_), document)
```

is typed exactly as:

```telos
renderer.render(document)
```

provided the corresponding call key exists.

A runtime `Selector` that is not statically exact cannot manufacture a `CallKey`. Such sends use `Message.of(...).sendTo(...)`, `Dynamic`, or another explicitly dynamic reflective facility.

### Rule

- **PERFORM-CALL-KEY.** Typed `perform` is call-key-based static reflection, not a Dynamic message send.

---

# 16. Terminal dispatch miss and dNU

`doesNotUnderstand` handles only a terminal selector miss.

It does not handle:

- a selector whose route entry exists but whose argument checks fail;
- a route-set arm miss;
- an access failure;
- an ordinary raised error from the selected implementation.

Its generic form becomes:

```telos
impl Any {
  native doesNotUnderstand<
    TSel: Type,
    A: CompletePack<Type>,
    R,
  >(
    _ message: Message<TSel, A, R>,
  ) -> R
    where TSel <: Selector
}
```

The default implementation raises:

```telos
MessageNotUnderstood(
  receiver: self,
  sent: message,
)
```

where ordinary covariance permits conversion to `AnyMessage`.

### Result discipline

An override must produce `R`.

Because `R` is abstract in the generic body, an implementation cannot fabricate an unchecked result.

It may obtain an `R` through mechanisms such as:

```text
checked decoding
reified type testing
another typed/dynamic send whose result is checked as R
super.doesNotUnderstand(message)
Never-producing failure
```

A native override is subject to the same runtime result check.

### Selector refinement

Because `message.selector` has type `TSel`, matching an abstract message selector may refine `TSel`.

Conceptually:

```telos
doesNotUnderstand<TSel: Type, A: CompletePack<Type>, R>(
  _ message: Message<TSel, A, R>,
) -> R
  where TSel <: Selector
{
  match message.selector {
    #server => ...
    #port   => ...
    _       => super.doesNotUnderstand(message)
  }
}
```

Within an exact-selector arm, the checker may refine `TSel` to that selector singleton.

This does not automatically determine `A` or `R`. The handler still uses `decode<B>()`, reified tests, or other ordinary evidence to refine those facts.

### Rules

- **DNU-MISS-ONLY.** dNU runs only after terminal selector lookup failure.
- **DNU-MESSAGE-TYPED.** dNU receives the caller message with selector, argument, and result typing intact.
- **DNU-GENERIC-FORM.** Every override is generic in `TSel`, `A`, and `R`.
- **DNU-RESULT-TYPED.** Every override returns `R`.
- **DNU-NO-ROUTE-ARM.** dNU is not an overload set and is not route-selected by the rejected message's types.

---

# 17. Invocation

Interception preserves two distinct typed facts:

```text
Site
    the initiating caller's call key

Arm
    the exact interceptable route arm selected
    for the evaluated argument values
```

The runtime constructs:

```telos
native primitive class Invocation<
  S,
  Site,
  Arm,
> is Object
  where Site |= Call<S>,
        Arm |= Intercepted<S>
{
  /// Selected-arm typed view of the already evaluated arguments.
  native arguments -> Arm::Arguments

  /// Exact caller selector.
  const selector -> Site::Sel { Site::Sel }

  /// Reified Site::Generics.
  const typeArguments -> PositionalPack<TypeDescriptor> { … }

  /// Continue with the original arguments.
  native proceed() -> Arm::Result

  /// Continue with replacement arguments valid for the selected arm.
  native proceed(
    with arguments: Arm::Arguments,
  ) -> Arm::Result

  /// Perform the represented ordinary send against another target.
  native forward(
    to target: S,
  ) -> Arm::Result

  /// Receiver-independent caller-site message.
  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result,
       >
}
```

Because `Site::Sel` occurs in type position in `Message`, it denotes that exact selector's singleton type.

No selector information is erased by `Invocation.message`.

---

# 18. Invocation construction invariant

An `Invocation<S,Site,Arm>` may be constructed only by the compiler/runtime and only when all of the following hold:

```text
Site |= Call<S>

Arm |= Intercepted<S>

Site::Sel == Arm::Sel

Site::Generics == Arm::Generics

Arm denotes the declared route arm actually selected
for the evaluated argument values

Arm::Result <: Site::Result
```

The equality of selectors is exact selector-value equality.

The equality of generic arguments is exact semantic type-pack equality.

The result relation follows route monotonicity and ensures an interceptor result valid for `Arm` is safe at the original caller site.

No corresponding subtype relation between:

```text
Arm::Arguments
Site::Arguments
```

is required.

The evaluated argument values themselves are the bridge: they satisfied the caller contract at the source site and the selected arm's entry contract during dispatch.

### Rules

- **INT-SITE-ARM.** Every invocation preserves both caller-site and selected-arm call keys.
- **INT-SELECTOR-EXACT.** `Site`, `Arm`, `Invocation.selector`, and `Invocation.message.selector` denote the same exact operation.
- **INT-GENERICS-EXACT.** `Site` and `Arm` share the same fixed `G`.
- **INT-RESULT-SUB.** `Arm::Result <: Site::Result`.
- **INT-ARGUMENTS-DISTINCT.** Caller and selected-arm argument packs remain distinct facts.
- **INT-NO-REWRITE.** Selecting an arm does not rewrite caller message indices.

---

# 19. `Invocation.message`

`Invocation.message` is specifically the caller-site message:

```telos
Message<
  Site::Sel,
  Site::Arguments,
  Site::Result,
>
```

It is not:

```telos
Message<
  Arm::Sel,
  Arm::Arguments,
  Arm::Result,
>
```

even though:

```text
Site::Sel == Arm::Sel
```

The distinction is important.

Suppose a caller has:

```text
Site::Arguments = Pack<Animal>
```

while runtime selection chooses:

```text
Arm::Arguments = Pack<Dog>
```

The invocation exposes:

```telos
invocation.arguments
```

at the selected-arm type:

```telos
Pack<Dog>
```

while:

```telos
invocation.message.arguments
```

remains typed according to:

```telos
Pack<Animal>
```

This preserves both pieces of information without conflation.

### Rule

- **INT-MESSAGE-CALLER.** `Invocation.message` always reflects `Site`, never `Arm`.

---

# 20. `Proceed`

`Proceed` represents the continuation toward the wrapped target:

```telos
native primitive class Proceed<S, Arm> is Function
  where Arm |= Call<S>
{
  native callWith(
    _ arguments: Arm::Arguments,
  ) -> Arm::Result
}
```

It is a capability object, not a reflected method.

It may be called zero, one, or multiple times.

Calling it does not mean:

> invoke the originally selected implementation object directly.

Instead, each invocation performs an ordinary live target send under the current dispatch world using:

```text
Arm::Sel
Arm::Generics
Arm::Arguments
```

as the static contract.

The target may therefore select a more-specific runtime arm.

Route monotonicity guarantees that the selected result remains a subtype of:

```telos
Arm::Result
```

### Rules

- **PROCEED-REPEATABLE.** Proceed is not one-shot.
- **PROCEED-LIVE.** Each call performs an ordinary target send in the world current for that call.
- **PROCEED-RESELECTS.** Target dispatch may select a more-specific arm.
- **PROCEED-RESULT.** Every result is valid as `Arm::Result`.

---

# 21. `Invocation.proceed`

The zero-argument form:

```telos
invocation.proceed()
```

uses the invocation's original evaluated arguments.

The replacement form:

```telos
invocation.proceed(with: replacement)
```

requires:

```telos
replacement: Arm::Arguments
```

The replacement does not mutate:

```text
Site
Arm
Invocation.message
```

It starts another ordinary target send under the selected arm's typed call contract.

---

# 22. `Invocation.forward`

```telos
invocation.forward(to: other)
```

performs the represented ordinary call against another receiver `other: S`.

It does not invoke that receiver's public `perform` member.

It uses direct runtime send machinery with:

```text
Arm::Sel
Arm::Generics
Arm::Arguments
```

and may therefore dispatch to another legal implementation or more-specific arm on the new target.

Its result remains typed:

```telos
Arm::Result
```

---

# 23. Interceptors

Typed interception is expressed through an ordinary trait:

```telos
trait Interceptor<S> {
  around<Site, Arm>(
    _ invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= Call<S>,
          Arm |= Intercepted<S>
}
```

The handler is parametric in the call.

It receives both the caller site and selected arm as reified type parameters.

The handler cannot fabricate an arbitrary result because its result type depends on abstract `Arm`.

A typical interceptor may:

```telos
class LoggingInterceptor {
  around<S, Site, Arm>(
    _ invocation: Invocation<S, Site, Arm>,
  ) -> Arm::Result
    where Site |= Call<S>,
          Arm |= Intercepted<S>
  {
    log(invocation.selector)
    let result = invocation.proceed()
    log(result)
    result
  }
}
```

No interception path constructs an untyped message merely to invoke the handler.

dNU is not part of typed interception.

### Rules

- **INT-NO-ERASURE.** Typed interception never erases a call to an untyped dispatch envelope.
- **INT-PARAMETRIC.** Handler typing prevents unchecked fabrication of `Arm::Result`.
- **INT-REIFIED.** `S`, `Site`, and `Arm` are ground and reflectable during a concrete invocation.

---

# 24. Rekeying and transformers

A transformer changes the exposed surface while preserving typed correspondence between call keys.

```telos
intrinsic type Rekey<C, T>
```

For an intercepted key `C`, `Rekey<C,T>` denotes the corresponding key against transformed surface `T`.

For result mapping:

```text
Rekey<C, MapResults<S,F>>::Result
    == F<C::Result>

Rekey<C, MapResults<S,F>>::Arguments
    == C::Arguments
```

For argument mapping:

```text
Rekey<C, MapArguments<S,F>>::Result
    == C::Result

Rekey<C, MapArguments<S,F>>::Arguments
    == map F over C::Arguments
```

A transformer is therefore:

```telos
trait Transformer<S, T> {
  around<Site, Arm>(
    _ invocation: Invocation<S, Site, Arm>,
  ) -> Rekey<Arm, T>::Result
    where Site |= Call<S>,
          Arm |= Intercepted<S>,
          Rekey<Arm, T> |= Call<T>
}
```

The transformation applies to the selected arm.

It does not replace the initiating `Site`.

### Rule

- **INT-TRANSFORM-KEYS.** Transformation rekeys `Arm`; caller-site identity remains intact.

---

# 25. Reflection and `DynamicMethod`

A reflected `DynamicMethod` is one declaration arm.

Its erased invocation API becomes selector-typed:

```telos
native primitive class DynamicMethod {
  native invoke<
    TSel: Type,
    A: CompletePack<Type>,
    R,
  >(
    _ message: Message<TSel, A, R>,
    on receiver: Any,
  ) -> R
    where TSel <: Selector
}
```

`invoke` validates that:

```text
receiver is valid for the method holder
method.route accepts message.selector
generic instantiation is valid
arguments satisfy the method entry contract
result satisfies R
```

It invokes that `DynamicMethod` arm.

It does not perform route-set arm selection among sibling `DynamicMethod`s.

A `MethodTable` or Dynamic send performs selection before choosing a `DynamicMethod`.

---

# 26. `MessageNotUnderstood`

The terminal miss error remains:

```telos
data MessageNotUnderstood(
  receiver: Any,
  sent: AnyMessage,
)

impl Error for MessageNotUnderstood {
  message -> String {
    "\(receiver.class.name) does not understand '\(sent.selector)' " +
    "with \(sent.argumentTypes) -> \(sent.expects)"
  }
}

impl MessageNotUnderstood {
  selector -> Selector { sent.selector }

  suggestions -> List<Selector> {
    …
  }
}
```

Storing `AnyMessage` deliberately erases static precision at the error boundary.

The underlying message remains an ordinary reified value and may still retain a more precise exact runtime specialization.

---

# 27. Runtime representation

The logical types in this specification do not prescribe eager heap allocation.

### Message

A `Message` is logically immutable data.

When `TSel` is an exact selector singleton, the runtime need not physically store a second copy of the selector if it can recover that value from the reified specialization.

For:

```telos
Message<Selector, A, R>
```

the concrete selector value must remain available because the type index itself does not identify the exact selector.

Arguments may remain as an allocation-free immutable view while their source call frame remains valid, provided escape promotion preserves ordinary value semantics.

### Invocation and Proceed

`Invocation` and `Proceed` have logical `Object` capability semantics.

A nonescaping invocation may remain virtual or frame-local.

A nonescaping `Proceed` may likewise remain a lightweight runtime capability.

If either escapes or observable object identity is required, the runtime promotes the required state into GC-traced storage.

No promoted object may retain an invalid pointer to a dead stack frame.

Runtime-owned capability state is rooted across guest-language re-entry until ordinary GC reachability takes over.

### Allocation target

A no-op nonescaping interceptor should be implementable with zero heap allocation for:

```text
argument pack view
Message
Invocation
Proceed
```

unless the program actually demands a materialized value or observable identity.

---

# 28. Lazy message materialization

An `Invocation` need not create its `Message` eagerly.

```telos
invocation.message
```

is the materialization boundary.

If that getter is never evaluated, the runtime need not construct a standalone message value.

The caller-site selector, `A`, `R`, `G`, and already-evaluated arguments are nevertheless semantically available from the invocation state.

### Rule

- **INT-MESSAGE-LAZY.** Interception does not allocate a `Message` merely because an invocation exists.

---

# 29. Reflection safety

Reflection over `Invocation` or `Proceed` exposes only their declared public typed operations.

It does not expose:

```text
wrapped target
interceptor instance
continuation implementation
raw call-window pointers
internal dispatch cache entries
private VM route-selection state
```

Likewise, materializing a message does not expose implementation identity.

A message describes a send, not the method object that happened to handle it.

### Rules

- **INT-INVOCATION-OPAQUE.** Invocation is an opaque capability object.
- **INT-INVOCATION-NO-UNWRAP.** Reflection cannot recover its hidden continuation or target.
- **MSG-NO-IMPLEMENTATION-ID.** Message identity contains no selected-method identity.

---

# 30. Worked example: ordinary typed call

Given:

```telos
protocol Renderer {
  render(_ doc: Document) -> Image
}
```

and:

```telos
renderer.render(document)
```

the static call may correspond conceptually to:

```telos
type Site =
  CallKey<
    Renderer,
    #render(_),
    (),
    Pack<Document>,
  >
```

with:

```text
Site::Sel       == #render(_)
Site::Arguments == Pack<Document>
Site::Result    == Image
```

A message materialized from that site has:

```telos
Message<
  #render(_),
  Pack<Document>,
  Image,
>
```

No receiver is part of the message type.

---

# 31. Worked example: runtime arm specialization

Suppose:

```telos
class Visitor {
  visit(_ value: Animal) -> Node
  visit(_ value: Dog) -> DogNode
}
```

and the initiating caller has:

```telos
let animal: Animal = dog
visitor.visit(animal)
```

The site may be represented by:

```text
Site::Arguments == Pack<Animal>
Site::Result    == Node
```

while runtime selection chooses:

```text
Arm::Arguments == Pack<Dog>
Arm::Result    == DogNode
```

with:

```text
DogNode <: Node
```

The invocation exposes:

```telos
invocation.arguments
```

as:

```telos
Pack<Dog>
```

but:

```telos
invocation.message
```

remains:

```telos
Message<
  #visit(_),
  Pack<Animal>,
  Node,
>
```

That is intentional.

The arm is runtime dispatch evidence.

The message is caller-contract evidence.

---

# 32. Worked example: runtime selector message

```telos
let selector: Selector =
  Selector.parse(text).get()

let message =
  Message.of(selector, argument).get()
```

Because `selector` is not a static selector singleton, the message may have:

```telos
Message<
  Selector,
  Pack<Argument>,
  Any,
>
```

Its concrete selector remains a normal runtime component.

Sending it:

```telos
message.sendTo(target)
```

performs Dynamic dispatch.

There is no `CallKey` until and unless some separately typed operation proves applicability against a particular receiver surface.

---

# 33. Worked example: exact message construction

```telos
let message =
  Message.of(#save(_, force), document, force: true).get()
```

The selector literal may solve the selector type to its singleton:

```telos
Message<
  #save(_, force),
  Pack<Document, force: Bool>,
  Any,
>
```

Therefore:

```telos
message.selector
```

has the singleton type:

```telos
#save(_, force)
```

and code generic over this exact message can exploit that fact without comparing a general `Selector`.

---

# 34. Separation of responsibilities

The model can be summarized as follows:

| Abstraction | Receiver-relative | Exact selector | Caller pack | Selected arm | Result meaning |
|---|---:|---:|---:|---:|---|
| `Message<TSel,A,R>` | no | exact when `TSel` singleton | yes | no | message result contract |
| `CallKey<S,Sel,G,A>` | yes | always | yes | no | `ResultFor<S,Sel,G,A>` |
| `Invocation<S,Site,Arm>` | yes | always | through `Site` | yes | `Arm::Result <: Site::Result` |
| `Proceed<S,Arm>` | yes | always | selected-arm pack | selected contract | `Arm::Result` |
| `AnyMessage` | no | statically erased | statically erased | no | `Any` |

This division is normative.

A runtime implementation may share representation between these abstractions, but it must not collapse their semantic distinctions.

---

# 35. Normative invariants

| ID | Requirement |
|---|---|
| `CALL-SELECTOR-EXACT` | A call key always carries the caller's exact selector. |
| `CALL-SELECTOR-NO-REST` | Rest declaration shape never replaces caller selector identity. |
| `CALL-KEY-UNIQUE` | Exactly one call key exists per admissible `(S, Sel, G, A)`. |
| `CALL-KEY-RECEIVER` | A call key is receiver-relative applicability evidence. |
| `CALL-KEY-NOT-MESSAGE` | A message does not imply a call key or receiver applicability. |
| `MSG-SELECTOR-TYPED` | Selector type participates in `Message<TSel,A,R>`. |
| `MSG-SELECTOR-VALUE-AGREES` | `message.selector` always conforms to `TSel`. |
| `MSG-SELECTOR-EXACT-WHEN-KNOWN` | Statically exact operations materialize messages with singleton selector indices. |
| `MSG-SELECTOR-BROAD` | Runtime selector construction may use `Selector` as the selector index. |
| `MSG-COVARIANT` | `Message` is covariant in `TSel`, `A`, and `R`. |
| `MSG-ANY` | `AnyMessage` is `Message<Selector, Pack<***: Any>, Any>`. |
| `MSG-CALLER-ARGUMENTS` | `A` represents the caller contract and is not rewritten by arm selection. |
| `MSG-RESULT-CONTRACT` | `R` is the represented send's result contract and never selects a route. |
| `MSG-G-STATE` | `typeArguments` contains already-fixed generic arguments; empty permits future inference. |
| `MSG-OF-CHECKED` | `Message.of` checks selector/argument shape and starts with no fixed `G`. |
| `MSG-SEND-DYNAMIC` | `sendTo` performs Dynamic dispatch and checks the result against `R`. |
| `MSG-NO-IMPLEMENTATION-ID` | A message carries no selected-method identity. |
| `PERFORM-CALL-KEY` | Typed `perform` is based on inferred `CallKey` evidence. |
| `DNU-MISS-ONLY` | dNU runs only for terminal selector misses. |
| `DNU-MESSAGE-TYPED` | dNU preserves selector, argument, and result message typing. |
| `DNU-GENERIC-FORM` | dNU is generic in `TSel`, `A`, and `R`. |
| `PROCEED-REPEATABLE` | Proceed may be called zero or more times. |
| `PROCEED-LIVE` | Every proceed/forward operation performs a live ordinary target send. |
| `PROCEED-RESELECTS` | Live target dispatch may select a more-specific arm. |
| `INT-NONESCAPE-VIRTUAL` | Nonescaping invocation capabilities may remain allocation-free runtime views. |
| `INT-ESCAPE-PROMOTE` | Escaping capabilities are promoted to safe GC-traced storage. |
| `INT-TRANSFORM-KEYS` | Transformers rekey selected Arm without replacing initiating Site. |

---

# 36. Required amendments to adjacent specifications

## Selectors

No change to exact selector identity.

Retain:

```text
Selector is structural static data.
<Sel: Selector> is a static selector parameter.
A selector in type position denotes its singleton type.
```

Add that `Message` deliberately indexes over a selector **type** `TSel <: Selector`, allowing both singleton and broad selector types.

## Surfaces

Retain:

```telos
CallKey<S, Sel, G, A>
Call<S>
Intercepted<S>
Rekey<C, T>
```

without adding result expectation to the call-key identity.

`CallKey` remains unique per:

```text
(S, Sel, G, A)
```

## Typed dispatch

Replace:

```telos
Message<A, R>
```

with:

```telos
Message<TSel, A, R>
  where TSel <: Selector
```

Replace:

```telos
type AnyMessage =
  Message<Pack<***: Any>, Any>
```

with:

```telos
type AnyMessage =
  Message<Selector, Pack<***: Any>, Any>
```

Update dNU to be generic in `TSel`.

Update `ROUTE-MESSAGE-UNCHANGED` to state that runtime selection rewrites none of:

```text
TSel
A
R
already-fixed G
```

## Typed interception

Replace:

```telos
const selector -> Selector
```

with:

```telos
const selector -> Site::Sel
```

Replace:

```telos
native message
  -> Message<Site::Arguments, Site::Result>
```

with:

```telos
native message
  -> Message<
       Site::Sel,
       Site::Arguments,
       Site::Result,
     >
```

Strengthen `INT-MESSAGE-TYPED` to include exact caller selector typing.

## Errors

Retain:

```telos
data MessageNotUnderstood(
  receiver: Any,
  sent: AnyMessage,
)
```

The new `AnyMessage` definition supplies the required erasure.

## Methods

Update `DynamicMethod#invoke` to accept selector-indexed messages.

## Reified types

Message specializations participate in ordinary exact runtime type recovery.

An exact message may therefore have a reified type such as:

```telos
Message<
  #render(_),
  Pack<Document>,
  Image,
>
```

while a runtime-selector message may have:

```telos
Message<
  Selector,
  Pack<Document>,
  Image,
>
```

The runtime is not required to allocate a separate selector payload when the exact selector is derivable from a singleton specialization.

---

# 37. Acceptance tests

The implementation should establish at least the following behaviors.

```telos
// Exact selector typing.
let m = Message.of(#render(_), doc).get()
// m.selector is statically #render(_).

// Broad runtime selector.
let s: Selector = selectorFromInput()
let m = Message.of(s, doc).get()
// selector index is Selector.

// Erasure.
let a: AnyMessage =
  Message.of(#render(_), doc).get()

// Typed perform.
renderer.perform(#render(_), doc)
// same static result as renderer.render(doc).

// No call-key fabrication from runtime selector.
renderer.perform(s, doc)
// compile error when s is only Selector.

// Caller/arm distinction.
let animal: Animal = Dog()
visitor.visit(animal)
// intercepted Site may carry Animal while Arm carries Dog.

// Invocation message preserves Site.
invocation.message.arguments
// caller-site pack, not selected-arm pack.

// Invocation arguments preserve Arm.
invocation.arguments
// selected-arm pack.

// Selector agreement.
invocation.selector == invocation.message.selector

// dNU result contract.
let n: Int = dynamic.missing()
// dNU instantiated with R = Int.

// Dynamic result rejection.
let n: Int = message.sendTo(receiver)
// runtime TypeError if the result is not Int.

// Message.of shape mismatch.
Message.of(#render(_, debug), doc)
// checked/diagnosed as an argument-shape mismatch.

// Rest-backed route.
receiver.sum(1, 2)
// Site::Sel and message selector remain #sum(_,_),
// even if a RestMethod declaration handles it.

// Generic route.
receiver.map<Int>(f)
// materialized message carries fixed G = Pack<Int>.

// Re-send preserves fixed G.
invocation.message.sendTo(other)
// does not re-infer an already-fixed generic instantiation.

// No eager materialization.
interceptor that never reads invocation.message
// may execute without allocating Message.

// Repeated proceed.
invocation.proceed()
invocation.proceed()
// both are legal ordinary live target sends.
```

The implementation must additionally test exact and broad message upcasts to `AnyMessage`, multi-arm route selection, rest-backed calls, generic routes, Dynamic misses, result-boundary failures, escaping `Invocation`/`Proceed`, and reflection attempts against opaque capability state.

---

# 38. Core semantic statement

The complete model is:

```text
selector
    identifies the exact operation

A
    describes what the caller statically supplied

G
    describes the route generic instantiation already fixed

R
    describes the represented send's result contract

CallKey<S, Sel, G, A>
    proves the operation is valid against S

Message<TSel, A, R>
    carries the operation independently of any receiver

Site
    preserves the initiating valid call

Arm
    preserves the implementation region selected for actual arguments

Invocation<S, Site, Arm>
    preserves Site and Arm simultaneously

Proceed<S, Arm>
    resumes through an ordinary live send
```

No stage is permitted to erase information merely because a later stage has learned more precise information.

In particular:

```text
runtime arm specialization adds Arm
it does not mutate Site

rest resolution selects a declaration
it does not mutate Sel

interception adds Invocation
it does not turn the call into Dynamic

message materialization exposes the caller contract
it does not expose implementation identity

upcasting to AnyMessage loses static precision
it does not mutate the underlying represented send
```

This is the canonical typed call-envelope model.