# Typed callable capabilities

Status: **authoritative for Telos NEXT**, ratified 2026-11-16.

Telos exposes behavior as first-class capabilities without erasing the type
facts that made the capability safe to acquire.

This document owns the typing and world behavior of:

- `Method` and `BoundMethod`;
- live `Family` and `UnboundFamily`;
- checked `DynamicFamily`;
- snapshot `MethodFamily` and `BoundMethodFamily`;
- checked `DynamicMethod`;
- `Behavior` and method-table reflection.

The central distinction is **live virtual capability versus frozen exact
capability**. A live family performs a send when activated. An exact Method
invokes one captured implementation. A MethodFamily freezes an effective arm
set but may still perform route selection among that frozen set.

## 1. Capability matrix

| Capability | Receiver | Selector set | Implementation set | Activation world |
|---|---|---|---|---|
| `Family<P>` | bound | fragment `P` | virtual/live | latest world per activation |
| `UnboundFamily<S,P>` | unbound | fragment `P` | virtual/live | latest world after bind/activation |
| `DynamicFamily` | bound Dynamic | runtime spec | virtual/live checked | latest world |
| `Method<H,Sel,F>` | unbound | one exact operation/arm | one frozen arm | acquired world |
| `BoundMethod<H,Sel,F>` | bound | one exact operation/arm | one frozen arm | acquired world |
| `MethodFamily<S,P>` | unbound | fragment `P` | frozen snapshot arms | snapshot world |
| `BoundMethodFamily<P>` | bound | fragment `P` | frozen snapshot arms | snapshot world |
| `DynamicMethod` | unbound | one reflected declaration/arm | one frozen arm | acquired world |

No capability exposes its hidden receiver solely because it is first-class.

- **CALLABLE-CAPABILITY.** A callable object carries only the authority and
  implementation state specified by its capability class.
- **CALLABLE-NO-ERASURE.** Typed acquisition does not widen a route/fragment to
  Dynamic merely because the operation becomes first-class.
- **CALLABLE-NO-RECEIVER-UNWRAP.** Bound families and bound methods do not
  expose their receiver through ordinary reflection.

## 2. Family specifications

A family specification describes the selector domain a reference acquired.

Conceptually:

```telos
intrinsic data FamilySpec(
  pattern: SelectorPattern,
  side: DispatchSide,
)
```

The exact representation may include already-normalized exact/rest facts, but
its semantics are a selector-pattern capability, not textual lookup.

For static receiver/surface `S` and pattern `Ptn`:

```text
fragment = PickOf<S, Ptn>
```

computed under the acquisition site's viewer.

- **FAM-FRAGMENT.** A typed family is indexed by the protocol fragment it may
  activate.
- **FAM-EXACT-PRESENT.** An exact selector reference requires
  `S |= Understands<Sel>`; compatible rest resolution counts as present.
- **FAM-PATTERN-EMPTY-OK.** A broad pattern may statically select an empty
  extension fragment; tooling may lint it.
- **FAM-REST-SYMBOLIC.** Broad family specifications retain symbolic rest
  declarations rather than enumerating exact selectors.

## 3. Live bound Family

```telos
native primitive class Family<P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
}
```

A `Family<P>` is bound to a receiver but does not freeze a Method.

Activating it is an ordinary send to the hidden receiver in the latest world.
The activation syntax determines an exact selector `Sel`, fixes `G`,
synthesizes pack `A`, and requires:

```text
P |= Applies<Sel, G, A>
```

The result is:

```text
ResultFor<P, Sel, G, A>
```

For one-arm entries, ordinary `Accepts`/callable typing reduces the same way.

- **FAM-VIRTUAL.** Activating a live Family is a normal send, including route
  selection, conditional behavior and target-world capture.
- **FAM-LIVE-WORLD.** Each activation captures the latest published dispatch
  world at the activation boundary.
- **FAM-NO-SEARCH.** Activation uses the acquired family specification and
  exact call shape; it does not perform a new selector-pattern search.
- **FAM-TYPED-NO-MISS.** A proven typed Family activation cannot reach dNU.
  Checked Dynamic-family activation is separate.
- **FAM-ROUTE.** Multi-arm family activation uses the same `Applies`,
  coverage and least-arm kernels as direct send syntax.
- **FAM-NO-RECEIVER.** The bound receiver is opaque.

A broad pattern may be inspectable without being directly callable for every
possible activation syntax. A concrete activation is legal only when its exact
selector is admitted by `spec` and its route contract is provable from `P`.

## 4. UnboundFamily

```telos
native primitive class UnboundFamily<S, P> is Object
  where P |= Protocol
{
  native spec -> FamilySpec
  native bind(_ receiver: S) -> Family<P>
}
```

`UnboundFamily<S,P>` is a live virtual capability awaiting a receiver.

It captures acquisition authority but no receiver.

- **FAM-UNBOUND.** Binding supplies only the receiver; it does not freeze an
  implementation.
- **FAM-UNBOUND-RECEIVER.** `bind` accepts `S`; no Dynamic receiver check is
  required.
- **FAM-UNBOUND-AUTHORITY.** The capability retains the acquisition site's
  viewer/authority provenance for members that were legitimately acquired.
- **FAM-UNBOUND-LIVE.** Activation after binding is a live Family send.

### Function conversion

If the fragment is callable as one operation under an expected function type,
an UnboundFamily may convert to that function shape with the receiver as its
first argument.

For a one-entry one-arm fragment:

```text
P = { Sel: (A...) -> R }

UnboundFamily<S,P>  <:  (S, A...) -> R
```

For a multi-arm single-entry fragment, conversion is permitted only when the
expected callable type safely covers the full route set.

With no expected callable type, the value remains an UnboundFamily.

- **FAM-UNBOUND-AS-FUNCTION.** Function conversion is contextual and preserves
  all route contracts.
- **FAM-UNBOUND-NO-GUESS.** A multi-arm family does not arbitrarily choose one
  arm merely to become a function.

## 5. Reference forms

Representative forms:

| Source | Type |
|---|---|
| `&x.render(_)` with `x: S` | `Family<PickOf<S,#render(_)>>` |
| `&x.render(...)` | `Family<PickOf<S,#render(...)>>` |
| `&S#render(_)` | `UnboundFamily<S, PickOf<S,#render(_)>>` |
| `&S#render(...)` | `UnboundFamily<S, PickOf<S,#render(...)>>` |
| associated `&Option<Int>::Some(_)` | Family over the corresponding Associated fragment |
| `&d.render(_)` with `d: Dynamic` | `DynamicFamily` |

The viewer used for `Pick` is the reference/acquisition site's module.

- **FAM-REFERENCE-VIEWER.** Acquisition may delegate only behavior visible to
  the acquiring viewer.
- **FAM-REFERENCE-EXACT.** Exact-selector references preserve that exact
  selector even if the implementation declaration is rest-backed.

## 6. DynamicFamily

```telos
native primitive class DynamicFamily is Function {
  native spec -> FamilySpec

  native typed<P>()
    -> Result<Family<P>, TypeError>
    where P |= Protocol
}
```

A DynamicFamily is bound to a Dynamic receiver and carries a runtime family
specification. Activation is a checked Dynamic send.

`typed<P>()` succeeds only when:

1. the runtime receiver's authorized reflected surface is a subtype of `P`;
2. the family specification admits every required extension entry used by
   `P`;
3. no viewer/authority escalation is needed.

- **FAM-DYNAMIC-BOUNDARY.** DynamicFamily activation uses the shared Dynamic
  generic-inference, route-selection, argument-check and result-check kernels.
- **FAM-DYNAMIC-TYPED.** `typed<P>()` is a checked narrowing operation; success
  returns an ordinary typed live Family.
- **FAM-DYNAMIC-NO-AUTHORITY-UPGRADE.** Runtime typing cannot manufacture access
  that the DynamicFamily did not capture at acquisition.

## 7. Method: one exact implementation arm

A Method is one captured implementation, not a selector family.

```telos
native primitive class Method<
  H,
  Sel: Selector,
  F,
> is Object
  where H |= Understands<Sel>
{
  const selector -> Selector { Sel }

  native declarationRoute -> DispatchRoute
  native holder -> TypeDescriptor
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native isFinal -> Bool
  native isConst -> Bool
  native attributes<T>() -> PositionalPack<T>

  native invokeOn<G: PositionalPack<Type>>(
    _ receiver: H,
    with arguments: Instantiated<Sel, F, G>::Arguments,
  ) -> Instantiated<Sel, F, G>::Result

  native bind(_ receiver: H)
    -> BoundMethod<H, Sel, F>
}
```

`F` is the captured arm's complete route contract. For a generic arm,
`Instantiated<Sel,F,G>` substitutes exactly `G` and validates its binder
before producing argument/result projections.

- **MTH-ONE-ARM.** Method denotes one implementation arm.
- **MTH-ROUTE.** `F` is the captured arm contract, not the whole selector's
  route set.
- **MTH-HOLDER-BOUND.** Acquisition proves `H <: holder`; invoking a typed
  Method on `H` needs no repeated dynamic holder check.
- **MTH-EXACT-ENTRY.** `invokeOn` executes the captured implementation. It
  performs no selector lookup, subclass redispatch or multi-arm selection.
- **MTH-G-FIXED.** Generic Method invocation uses exactly the supplied/inferred
  `G`; it does not invoke Dynamic generic inference.
- **MTH-DECL-ROUTE.** A rest-backed implementation retains its symbolic source
  declaration route even though `Sel` is the exact selector specialization
  for which the Method was acquired.
- **MTH-FROZEN.** Later world publication does not replace the captured Method
  body/identity. Ordinary sends performed by that body are still live.
- **MTH-REFLECT-METADATA.** Method reflection exposes safe descriptors and
  declaration metadata, not bytecode or hidden execution environment.

### One-arm elision

When `Sel` has exactly one arm in the acquisition fragment, `F` may be
elaborated/inferred from the selector.

For multi-arm entries, acquisition identifies one declared arm explicitly by
its declared argument pack.

Conceptual helper:

```telos
type ArmRoute<
  P,
  Sel: Selector,
  A: CompletePack<Type>
> = /* the unique declared arm route in P at declared pack A */
```

- **MTH-ARM-ACQUIRE.** An explicit arm pack must identify exactly one declared
  arm.
- **MTH-ELIDE.** Arm route information may be omitted only where the selector
  is statically one-arm.

## 8. BoundMethod

```telos
native primitive class BoundMethod<
  H,
  Sel: Selector,
  F,
> is Function
```

A BoundMethod stores:

- the hidden receiver;
- the exact Method/arm identity;
- required captured execution/conformance environment.

Activation instantiates the exact Method route and invokes it directly.

- **MTH-BIND-EXACT.** Binding a Method does not turn it back into a virtual
  family.
- **MTH-BOUND-WORLD.** Publication cannot replace the captured implementation.
- **MTH-BOUND-NO-RECEIVER.** Reflection does not reveal the hidden receiver.
- **MTH-BOUND-NO-SELECT.** Activation never route-selects another arm.

## 9. Snapshot MethodFamily

```telos
native primitive class MethodFamily<S, P>
  where P |= Protocol
{
  native spec -> FamilySpec
  native owner -> TypeDescriptor
  native methods -> PositionalPack<DynamicMethod>

  native methodFor<
    A: CompletePack<Type>,
    Sel: Selector,
  >(_ selector: Sel)
    -> Method<S, Sel, ArmRoute<P, Sel, A>>
    where P |= Understands<Sel>

  native bind(_ receiver: S)
    -> BoundMethodFamily<P>
}
```

A MethodFamily captures the owner's **effective implementations** matching the
specification in one dispatch world.

It is a snapshot, not a live virtual lookup.

- **FAM-SNAPSHOT-EFFECTIVE.** Acquisition captures effective arms after
  inheritance, impl contributions, conditional applicability and shadowing for
  the owner/world.
- **FAM-SNAPSHOT-FROZEN.** Later publication does not add, remove or replace
  arms in the snapshot.
- **FAM-SNAPSHOT-SELECTS.** Activation may still choose among captured arms
  using the ordinary least-arm route kernel.
- **FAM-SNAPSHOT-NO-REDISPATCH.** Receiver subclass identity does not discover
  new implementations outside the captured set.
- **FAM-OWNER-BOUND.** Typed acquisition proves the receiver type accepted by
  the MethodFamily is compatible with the snapshot owner/holders.
- **FAM-METHODFOR-ARM.** Typed `methodFor` returns one exact Method arm from
  the frozen snapshot.

## 10. BoundMethodFamily

```telos
native primitive class BoundMethodFamily<P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
}
```

A BoundMethodFamily stores one hidden receiver plus a frozen MethodFamily
snapshot.

Activation:

1. determines the exact selector from call shape/spec;
2. fixes `G`;
3. selects among the frozen admitted arms;
4. invokes the selected captured Method.

- **FAM-BOUND-SNAPSHOT.** BoundMethodFamily is frozen with respect to
  implementation discovery.
- **FAM-BOUND-ROUTE.** It may perform route selection among captured arms.
- **FAM-BOUND-NO-RECEIVER.** The bound receiver remains opaque.

This is distinct from BoundMethod, which contains one arm and never selects.

## 11. Behavior#>> and AnyMethodFamily

`Behavior#>>` is the canonical snapshot-family acquisition operator for class
objects.

```telos
native primitive class Behavior is Object {
  final const intrinsic native >>(
    _ pattern: SelectorPattern
  ) -> AnyMethodFamily
}
```

For a statically known behavior and static pattern, the compiler refines the
result to:

```text
MethodFamily<S, PickOf<S, pattern>>
```

where `S` is the behavior's represented instance type/surface under the
acquisition viewer.

The erased supertype for arbitrary snapshots is conceptually:

```telos
type AnyMethodFamily =
  MethodFamily<Never, protocol {}>
```

It is inspectable but does not create receiver authority from `Never`.

- **BEH-SHIFT-SNAPSHOT.** `>>` always acquires a snapshot family.
- **BEH-SHIFT-REFINE.** Static receiver/pattern facts refine the result to the
  precise MethodFamily type.
- **BEH-SHIFT-NO-LIVE.** `>>` does not create a virtual Family.

## 12. DynamicMethod

A DynamicMethod is one exact reflected implementation handle whose static route
type is not yet proven to user code.

```telos
native primitive class DynamicMethod is Object {
  native route -> DispatchRoute
  native selector -> Option<Selector>
  native holder -> TypeDescriptor
  native signature -> CallableSignature
  native kind -> ImplementationKind
  native isConditional -> Bool
  native isFinal -> Bool
  native isConst -> Bool
  native attributes<T>() -> PositionalPack<T>

  native typed<H, Sel: Selector, F>()
    -> Result<Method<H, Sel, F>, TypeError>
    where H |= Understands<Sel>

  native invoke<
    TSel <: Selector,
    A <: Pack<***: Any>,
    R,
  >(
    _ message: Message<TSel, A, R>,
    on receiver: Any,
  ) -> R
}
```

### Checked narrowing

`typed<H,Sel,F>()` succeeds only if:

- `H <: holder` under the authorized viewer;
- the declaration route accepts exact `Sel`;
- the arm specialized at `Sel` is a callable subtype of `F`;
- required generic constraints are representable/provable.

Success returns a frozen typed Method for the same implementation identity.

### Checked exact invocation

`invoke(message,on:)`:

1. checks receiver membership/holder applicability;
2. uses the Message fixed `G` when present, otherwise performs the exact
   generic operation required by the Method declaration;
3. checks Message arguments against this one arm;
4. invokes this exact implementation;
5. checks the result against Message `R`.

It never route-selects another method.

- **MTH-DYNAMIC-ONE-ARM.** DynamicMethod is one implementation arm.
- **MTH-DYNAMIC-TYPED.** `typed` is the only checked conversion to a Method.
- **MTH-DYNAMIC-INVOKE-EXACT.** Dynamic invoke checks and calls this handle; it
  does not perform virtual selector dispatch.
- **MTH-DYNAMIC-RESULT.** The result is checked against the Message caller
  contract.

## 13. Method tables and DynamicRoute

Behavior reflection exposes declared/effective Method tables without erasing
route structure.

```telos
intrinsic data MethodTable internal(
  entries: PositionalPack<DynamicMethod>,
)

impl MethodTable {
  native lookup(
    _ selector: Selector
  ) -> PositionalPack<DynamicMethod>

  native resolve(
    _ selector: Selector,
    typeArguments: PositionalPack<TypeDescriptor>,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<DynamicMethod>

  native resolveDynamic(
    _ selector: Selector,
    for arguments: PositionalPack<TypeDescriptor>,
  ) -> Option<MethodResolution>
}
```

`lookup` returns exact declared arms for the selector. Rest declarations are
retained once in table enumeration and are considered by `resolve`.

`resolve` uses already-fixed `G`.
`resolveDynamic` runs shared Dynamic-G inference and then fixed-G resolution.

- **MTH-TABLE-SAME-KERNEL.** Table resolution uses the same route kernel as
  ordinary dispatch.
- **MTH-TABLE-SCOPE.** Resolution searches only the represented table/snapshot.
- **MTH-TABLE-NO-AUTHORITY.** Possessing reflected table metadata does not grant
  permission to invoke inaccessible behavior.

## 14. Typed Behavior

The typed Behavior surface is:

```telos
native primitive abstract base class Behavior is Object {
  native superclass -> Option<Class>
  native name -> String

  native methods -> MethodTable
  native effectiveMethods -> MethodTable

  native surface -> SurfaceDescriptor

  final const intrinsic native >>(
    _ pattern: SelectorPattern
  ) -> AnyMethodFamily

  native methodFamily<S, P: SelectorPattern>(
    _ pattern: P
  ) -> MethodFamily<S, PickOf<S, P>>

  native method<
    S,
    A: CompletePack<Type>,
    Sel: Selector,
  >(_ selector: Sel)
    -> Method<S, Sel, ArmRoute<S, Sel, A>>

  native hasInstance(_ value: Any) -> Bool
  native attributes -> PositionalPack<Any>
  native attributesOfType<T>() -> PositionalPack<T>
}
```

The exact generic spelling may be elaborated by the compiler from the behavior
value's represented type; the semantic results above are normative.

`hasInstance` is explicit nominal class-ancestry reflection. It is not the
general semantic `is` operator and does not pretend to test arbitrary
structural/applied type membership.

- **BEH-TYPED-METHODS.** Typed static acquisition returns Method/MethodFamily
  capabilities rather than `Object`.
- **BEH-SURFACE.** Surface reflection reports the authorized viewer-relative
  semantic surface.
- **BEH-HASINSTANCE-NOMINAL.** `hasInstance` means class ancestry only.
- **BEH-NO-DYNAMIC-API.** Behavior's core typed API uses `Any` or typed
  capabilities; Dynamic appears only in the explicit Dynamic* boundary
  classes.

## 15. Root callable queries

The reserved `Any` query members operate on the receiver object itself and
provide reflection/narrowing without exposing a hidden receiver.

Their callable layer contracts are:

```telos
respondsTo(_ selector: Selector) -> Bool
methodFor(_ selector: Selector) -> Option<DynamicMethod>
```

`respondsTo` is the single operational selector query. It follows ordinary
surface resolution order: exact entry first, then an admitted symbolic rest
declaration, with conditional-member guards evaluated in the captured query
world. Because the query receives only a Selector, `true` means that the
operation resolves at selector level; it does not assert that every possible
future argument pack will be admitted by a multi-arm route set.

There is no separate `understands` root method. Exact-entry-only inspection is
available through surface/reflection lookup APIs; duplicating it as a second
Boolean object query would give two nearly synonymous operational predicates
with an unintuitive exact-vs-rest distinction.

`methodFor` resolves an exact selector against the receiver's current
effective behavior and, when present and unambiguous as one concrete arm,
returns a frozen checked `DynamicMethod` handle for that implementation.
For a multi-arm selector where the selector alone does not determine one arm,
the query returns `None`; callers use the MethodTable/DynamicRoute resolution
API with argument type descriptors.

- **CALLABLE-ROOT-QUERY.** Root callable queries inspect the receiver's own
  effective behavior in the captured query world.
- **CALLABLE-ROOT-RESPONDS.** `respondsTo` performs exact-then-rest selector
  resolution and is semantically sealed; arbitrary user code cannot forge its
  Boolean result or its compiler refinement evidence.
- **CALLABLE-ROOT-MULTIARM.** `methodFor` never guesses one arm from a
  multi-arm set without argument information.
- **CALLABLE-ROOT-PROXY.** On a proxy, these operations observe generated proxy
  stubs, never the hidden target.
- **CALLABLE-ROOT-NARROWING.** Static narrowing based on `respondsTo` is sound
  only for selector contracts the static surface declares as optional/stuck in
  a way the branch can refine. The narrowing is justified by the sealed root
  query semantics, not by an arbitrary overridable Bool-returning method.

## 16. Authority capture

First-class callable capabilities can delegate authority. That delegation must
be explicit and monotone.

At acquisition, the compiler/runtime records immutable provenance sufficient
to authorize later activation of the acquired fragment.

- **FAM-AUTHORITY-CAPTURED.** Family/Method acquisition captures the creator's
  legitimate viewer authority needed by the acquired capability.
- **FAM-AUTHORITY-NO-EXPAND.** Later callers cannot expand that authority by
  possessing the capability.
- **FAM-AUTHORITY-FRAGMENT.** Captured authority applies only to the selectors
  and route contracts represented by the capability.
- **FAM-AUTHORITY-REFLECTION.** Reflecting a capability does not reveal the
  authority token/provenance as a reusable permission object.
- **FAM-ESCAPE-LINT.** Tooling may warn when a capability containing non-public
  authority escapes its intended lexical/package boundary; the capability is
  still semantically valid if the program explicitly passes it.

The same authority model is reused by proxies in
[typed-interception.md](typed-interception.md).

## 17. World and freezing rules

A capability's category determines its relationship to dispatch worlds.

### Live capabilities

`Family`, `UnboundFamily` and `DynamicFamily` are live.

Possession stores selector/fragment/authority facts, not an implementation
body. Each activation starts a fresh send and captures the then-current world.

### Exact handles

`Method`, `BoundMethod` and `DynamicMethod` are exact frozen handles.
Their implementation identity remains the one acquired.

### Snapshot families

`MethodFamily` and `BoundMethodFamily` freeze the effective arm inventory
captured at acquisition. They may route-select among those arms but do not
discover newly published arms.

- **CALLABLE-LIVE.** Live family activation uses the current world.
- **CALLABLE-EXACT-FROZEN.** Exact handles retain implementation identity.
- **CALLABLE-SNAPSHOT-FROZEN.** Snapshot families retain arm inventory.
- **CALLABLE-BODY-SENDS-LIVE.** Ordinary sends executed inside a frozen Method
  body are fresh live sends unless separately captured as exact handles.

## 18. Proxies and callable reflection

A generated proxy is itself an ordinary behavior-bearing object.

Therefore callable acquisition on a proxy observes the proxy:

- `proxy.class` is the generated proxy behavior;
- `proxy.respondsTo` performs exact-then-rest resolution against generated
  proxy entries;
- `proxy.methodFor` returns the one logical generated Method arm only when
  the selector determines exactly one arm; multi-arm entries return `None`
  until argument-aware resolution is used;
- `proxy.class.methods/effectiveMethods` enumerate safe logical generated
  Method arms, not physical route trampolines;
- a live Family bound to the proxy activates through its generated entry
  trampolines;
- a MethodFamily snapshot acquired from the proxy freezes the logical generated
  arms;
- reflection never substitutes the hidden target's Method or Family.

- **CALLABLE-PROXY-SELF.** Reflection/acquisition acts on the proxy capability,
  not its hidden target.
- **CALLABLE-PROXY-NO-UNWRAP.** No family/method API recovers proxy target,
  interceptor or continuation state.
- **CALLABLE-PROXY-ROUTE.** A live family activation on a proxy follows the same
  interception/transformation path as direct send syntax.

## 19. Function root and erased callable boundary

`Function` is the operational root for first-class callable values.
Typed subclasses derive their callable contract from their own parameters
rather than inheriting an untyped universal signature.

An explicitly erased Function value is a checked boundary. The implementation
must inspect/recover the concrete callable contract, check arguments and check
the caller result exactly as required by [typed-dispatch.md](typed-dispatch.md).

- **FUNC-TYPED-SUBCLASS.** BoundMethod/Family/BoundMethodFamily activation is
  typed by their specific contracts.
- **FUNC-ERASED-CHECKED.** Erased Function activation is an explicit checked
  boundary; it does not justify Dynamic inside the typed subclasses.
- **FUNC-NO-DOUBLE-DISPATCH.** Calling a typed callable capability does not
  first route through an untyped `Function#call` and then re-dispatch.

## 20. Reflection safety

Callable reflection is total over public callable metadata but intentionally
does not expose executable internals.

Reflection may expose:

- exact selectors and declaration routes;
- callable signatures and route descriptors;
- holder/owner descriptors;
- implementation kind;
- const/final metadata;
- attributes;
- snapshot membership.

Reflection does not expose:

- source closure environment;
- bytecode as ordinary language data;
- bound receiver;
- creator authority token;
- proxy target/interceptor;
- continuation captures.

Tooling/debugger authority can be specified separately from ordinary language
reflection.

## Invariants

| ID | Statement |
|---|---|
| CALLABLE-CAPABILITY | first-class callable values carry explicit typed authority |
| FAM-FRAGMENT | typed families are indexed by protocol fragments |
| FAM-VIRTUAL | live Family activation is an ordinary send |
| FAM-LIVE-WORLD | every live activation captures a fresh current world |
| FAM-NO-SEARCH | activation does not redo selector-pattern acquisition |
| FAM-UNBOUND | UnboundFamily binding remains virtual/live |
| FAM-DYNAMIC-BOUNDARY | DynamicFamily is a checked Dynamic boundary |
| MTH-ONE-ARM | Method denotes one exact implementation arm |
| MTH-EXACT-ENTRY | Method invocation never redispatches |
| MTH-FROZEN | Method implementation identity survives later publication |
| FAM-SNAPSHOT-EFFECTIVE | MethodFamily captures effective arms |
| FAM-SNAPSHOT-FROZEN | snapshot arm inventory does not change |
| FAM-SNAPSHOT-SELECTS | frozen families may least-arm select among captured arms |
| MTH-DYNAMIC-TYPED | DynamicMethod narrows to Method only after checks |
| MTH-TABLE-SAME-KERNEL | reflected resolution shares the route kernel |
| BEH-TYPED-METHODS | Behavior returns typed callable capabilities |
| FAM-AUTHORITY-CAPTURED | acquisition captures legitimate creator authority |
| FAM-AUTHORITY-NO-EXPAND | possession cannot widen captured authority |
| CALLABLE-PROXY-SELF | proxy reflection observes proxy stubs, not hidden target methods |
| FUNC-ERASED-CHECKED | erased Function activation is an explicit checked boundary |
