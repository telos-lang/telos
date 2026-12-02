# Typed callable capabilities

Status: **authoritative for Telos NEXT**, ratified 2026-11-16; amended 2026-11-30.

Telos exposes behavior as first-class capabilities without erasing the type
facts that made the capability safe to acquire.

This document owns the execution typing of:

- `Method` and `BoundMethod`;
- `Family` and `UnboundFamily` deferred-dispatch capabilities;
- the shared callable rules consumed by `AssociatedFamily`, whose dedicated semantics are owned by [associated-family.md](associated-family.md);
- checked `DynamicFamily`;
- frozen `UnboundFrozenFamily` and `FrozenFamily`;
- acquired exact `DynamicMethod`;
- static callable-capability acquisition/refinement.

Descriptor-only reflection and erased runtime Behavior acquisition are owned by
[callable-reflection.md](callable-reflection.md). Capability authority is owned
by [authority.md](authority.md), and publication/world lifetime by
[worlds.md](worlds.md).

The central distinction is **live virtual capability versus frozen exact
capability**. A live family performs a send when activated. An exact Method
invokes one captured implementation. A UnboundFrozenFamily freezes an effective arm
set but may still perform route selection among that frozen set.

## 1. Capability matrix

| Capability | Receiver | Selector set | Implementation set | Authority category | Activation world |
|---|---|---|---|---|---|
| `Family<P>` | bound | fragment `P` | virtual/live | operation | latest world per activation |
| `UnboundFamily<S,P>` | unbound | fragment `P` | virtual/live | operation | latest world after bind/activation |
| `AssociatedFamily<P>` | associated owner retained | associated fragment `P` | associated callable selection | operation | associated activation world |
| `DynamicFamily` | bound Dynamic | runtime spec | virtual/live checked | operation after narrowing | latest world |
| `Method<H,Sel,F>` | unbound | one exact operation/arm | one frozen arm | implementation | acquired implementation |
| `BoundMethod<H,Sel,F>` | bound | one exact operation/arm | one frozen arm | implementation | acquired implementation |
| `UnboundFrozenFamily<S,P>` | unbound | fragment `P` | frozen snapshot arms | snapshot | snapshot world |
| `FrozenFamily<P>` | bound | fragment `P` | frozen snapshot arms | snapshot | snapshot world |
| `DynamicMethod` | unbound | one acquired declaration/arm | one frozen arm | implementation | acquired implementation |

No capability exposes its hidden receiver solely because it is first-class.

### Variance

The family capabilities have explicit conservative variance:

```telos
Family<+P>
UnboundFamily<-S, +P>
AssociatedFamily<+P>
UnboundFrozenFamily<-S, +P>
FrozenFamily<+P>
```

`P` is covariant under ordinary protocol subtyping, including the closed-tail
exactness rule SURF-CLOSED-SUB. Extra selectors do not establish a subtype of
a smaller closed fragment. Explicit bound Family restriction is a separate
capability-forming operation (§3), not a variance conversion. The unbound receiver
parameter `S` is contravariant because `bind` consumes an `S`; a capability
that accepts a wider receiver domain is valid where one accepting a narrower
domain is expected.

Exact implementation handles remain invariant:

```text
Method<H,Sel,F>
BoundMethod<H,Sel,F>
DynamicMethod
```

Their holder/selector/arm parameters participate in exact implementation
identity and authority; no implicit exact-handle variance is derived from
callable parameter/result variance.

- **CALLABLE-VARIANCE-FRAGMENT.** Family/snapshot fragment parameter `P` is
  covariant.
- **CALLABLE-VARIANCE-RECEIVER.** Unbound receiver parameter `S` is
  contravariant.
- **CALLABLE-VARIANCE-EXACT-INVARIANT.** Exact Method capability parameters are
  invariant.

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
For an explicitly restricted Family, the semantic scope also retains its
certified closed exact/rest fragment. A single acquisition pattern need not
represent an arbitrary restricted subset; pattern matching alone is therefore
not sufficient to authorize activation, including erased activation. The
exposed specification must describe the effective scope, not purport to
grant the original unrestricted pattern.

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
native primitive class Family<+P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec

  native restrict<Q>() -> Family<Q::Closed>
    where Q |= Protocol,
          P <: Q::Requirements::Open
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

### Explicit Family restriction

`family.restrict<Q>()` forms a bound live Family over the existing acquired
capability, without reacquiring behavior from its hidden receiver. Coverage
is proven from its retained fragment `P` by ordinary subtyping against
`Q::Requirements::Open`, not from the receiver's nominal surface. The
result promises `Family<Q::Closed>`.

The new effective activation domain is the required extension domain of
`Q::Closed` intersected with the original acquired scope. The ordinary
coverage proof and acquired-scope evidence must establish every required
route of Q, including all shapes of a symbolic rest domain. The reserved
root base of the protocol is not an additional set of acquired target
operations. Optional entries are not independently acquired or exposed;
a retained required rest domain continues to admit its certified exact
shapes. The effective closed fragment must satisfy `Q::Closed`, including
optional/rest soundness. Failure to establish these obligations rejects
restriction; it never widens the source authority.

- **FAM-RESTRICT-COVERAGE.** Restriction proves `P <: Q::Requirements::Open`
  with ordinary structural subtyping and the acquired scope.
- **FAM-RESTRICT-CLOSED.** The effective activation scope is closed to
  certified retained required routes. It cannot expose omitted source
  selectors through spec, reflection, erased activation or further narrowing.
- **FAM-RESTRICT-AUTHORITY.** Restriction retains the same opaque receiver,
  dispatch side, and no more than the original operation authority. No
  receiver lookup, new acquisition or invocation occurs during restriction.
- **FAM-RESTRICT-LIVE.** Each activation remains an ordinary live send
  subject to WORLD-PROOF-STABLE. Retained routes preserve source proof
  dependencies; no implementation is frozen.
- **FAM-RESTRICT-RESULT.** The resulting effective fragment must be a subtype
  of the promised closed fragment; runtime and static materialization must
  enforce the same scope. No widening via Function erasure is permitted.

Only the bound live Family API is ratified here. This amendment does not
introduce a restrict member on unbound, associated, frozen or Dynamic
families. Their existing acquisition, binding and checked-narrowing contracts
remain unchanged.

## 4. UnboundFamily

```telos
native primitive class UnboundFamily<-S, +P> is Object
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

If the fragment denotes one selector operation under an expected callable
type, an UnboundFamily may contextually convert to that callable shape with the
receiver as its first argument.

For a one-entry one-arm fragment:

```text
P = { Sel: (A...) -> R }

UnboundFamily<S,P>  <:  (S, A...) -> R
```

For a multi-arm **single-selector** fragment, conversion is permitted only when
the expected callable type safely covers the complete route set and preserves
its result contract.

A selector-pattern or whole-family capability spanning multiple exact selector
shapes does not collapse into one function signature. Conversion never chooses
one selector or one arm merely because a function type is expected.

This is a static callable-type conversion; it does not turn the unbound value
into an instance of runtime class `Function`. With no expected callable type,
the value remains an UnboundFamily.

- **FAM-UNBOUND-AS-FUNCTION.** Function conversion is contextual, single-selector
  and preserves the complete route contract.
- **FAM-UNBOUND-NO-GUESS.** Conversion never invents a selector or chooses one
  arm merely to satisfy an expected function type.
- **FAM-UNBOUND-NOT-FUNCTION-CLASS.** Callable-type conversion does not change
  the runtime representation category of UnboundFamily.

## 5. Reference forms

Representative forms:

| Source | Type |
|---|---|
| `&x.render(_)` with `x: S` | `Family<PickOf<S,#render(_)>>` |
| `&x.render(...)` | `Family<PickOf<S,#render(...)>>` |
| `&S#render(_)` | `UnboundFamily<S, PickOf<S,#render(_)>>` |
| `&S#render(...)` | `UnboundFamily<S, PickOf<S,#render(...)>>` |
| associated `&Option<Int>::Some(_)` | `AssociatedFamily<PickAssociatedOf<Option<Int>,#Some(_)>>` |
| `&d.render(_)` with `d: Dynamic` | `DynamicFamily` |

The viewer used for `Pick` is the reference/acquisition site's module.

- **FAM-REFERENCE-VIEWER.** Acquisition may delegate only behavior visible to
  the acquiring viewer.
- **FAM-REFERENCE-EXACT.** Exact-selector references preserve that exact
  selector even if the implementation declaration is rest-backed.

## 6. AssociatedFamily

`AssociatedFamily<P>` is the complete callable capability for an associated
`::` surface. Its owner is represented by `TypeDescriptor`; its fragment is
projected from `T::Associated`, not `T::Surface`.

Its normative acquisition, activation, constructor/Getter behavior, module
distinction and world semantics are specified in
[AssociatedFamily](associated-family.md).

Module-function references are ordinary bound `Family<P>` capabilities over
the module value and are not AssociatedFamily values.

## 7. DynamicFamily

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

### Standard-library erasure wrappers

The `Any*` family forms are deliberate standard-library erasure wrappers. They
do not add new dispatch categories or new VM Function representations.

`AnyFamily` erases the precise `P` of an already-acquired bound
`Family<P>` while retaining the underlying bound Family capability,
`FamilySpec`, receiver opacity and captured authority.

Conceptually it provides:

```telos
Family<P>.erase() -> AnyFamily

AnyFamily.function -> Function

AnyFamily.typed<P>()
    -> Result<Family<P>, TypeError>
    where P |= Protocol
```

`erase()` is deliberate and preserves a reified description of the retained typed fragment. `typed<P>()` succeeds only when the retained fragment safely satisfies the requested promise and no authority expansion is required.

`function` exposes the underlying capability only at the existing erased
`Function` boundary. Invocation therefore uses the ordinary checked erased
Function semantics rather than an AnyFamily-specific dispatch algorithm.

`AnyFrozenFamily` erases both `S` and `P` from an
`UnboundFrozenFamily<S,P>`. It retains the owner descriptor, family
specification, frozen inventory and bounded frozen-family authority.

Conceptually it provides:

```telos
UnboundFrozenFamily<S, P>.erase() -> AnyFrozenFamily

AnyFrozenFamily.spec -> FamilySpec
AnyFrozenFamily.owner -> TypeDescriptor
AnyFrozenFamily.methods -> PositionalPack<MethodDescriptor>

AnyFrozenFamily.typed<S, P>()
    -> Result<UnboundFrozenFamily<S, P>, TypeError>
    where P |= Protocol

AnyFrozenFamily.bind(_ receiver: Any)
    -> Result<Function, TypeError>
```

Erased binding checks receiver admissibility and returns the ordinary bound
frozen capability erased to `Function`. A caller that wants a precise
`FrozenFamily<P>` first narrows with `typed<S,P>()` and then uses typed
`bind`.

No `AnyMethod` capability is defined. The executable runtime-erased exact
Method form is `DynamicMethod`; `MethodDescriptor` is the separate
observation-only form.

- **FAM-ANY-ERASURE.** AnyFamily erases P from an existing Family without
  changing its dispatch semantics or authority.
- **FAM-ANY-FUNCTION-BOUNDARY.** Invocation through `AnyFamily.function` reuses
  the erased Function checked boundary.
- **FAM-ANY-FROZEN-ERASURE.** AnyFrozenFamily erases S/P from an existing
  UnboundFrozenFamily without changing its frozen inventory.
- **FAM-ANY-FROZEN-TYPED.** Checked narrowing may recover
  UnboundFrozenFamily<S,P> only after receiver-domain, fragment and authority
  compatibility are validated.
- **FAM-NO-ANY-METHOD.** DynamicMethod and MethodDescriptor already cover the
  executable-erased and descriptive exact-Method roles respectively.

## 8. Method: one exact implementation arm

A Method is one captured implementation, not a selector family.

The exact-arm instantiation helper is a transparent alias over the ordinary
one-entry `Accepts` rule:

```telos
type Instantiated<
  Sel: Selector,
  F,
  G: PositionalPack<Type>,
> = <OneEntry<Sel, F> as Accepts<Sel, G>>::Route
```

It is well-formed only when `G` matches the captured arm binder arity/bounds;
for a monomorphic arm `G == ()`. The result conforms to `CallShape`.

- **MTH-INSTANTIATED.** `Instantiated<Sel,F,G>` is the one-entry `Accepts`
  specialization of a captured arm: it adds no rule of its own, and it is
  ill-formed when `G` does not match the arm's binder arity and bounds.

```telos
native primitive class Method<
  H,
  Sel: Selector,
  F,
> is Object
  where H |= Understands<Sel>
{
  const selector -> Sel { Sel }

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

For multi-arm entries, exact acquisition identifies one declared arm explicitly
through the argument-pack evidence accepted by the acquisition API. The
resulting `DynamicMethod` can then be narrowed to the exact typed
`Method<H,Sel,F>`.

- **MTH-ARM-ACQUIRE.** Exact acquisition must identify exactly one declared arm
  before typed Method narrowing.
- **MTH-ELIDE.** Arm route information may be inferred only where the selector
  is statically one-arm.

## 9. BoundMethod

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

## 10. UnboundFrozenFamily

```telos
native primitive class UnboundFrozenFamily<-S, +P>
  where P |= Protocol
{
  native spec -> FamilySpec
  native owner -> TypeDescriptor
  native methods -> PositionalPack<MethodDescriptor>

  native methodFor<
    A: CompletePack<Type>,
    Sel: Selector,
  >(_ selector: Sel)
    -> Result<DynamicMethod, MethodAcquisitionError>
    where P |= Understands<Sel>

  native bind(_ receiver: S)
    -> FrozenFamily<P>
}
```

A UnboundFrozenFamily captures the owner's **effective implementations** matching the
specification in one dispatch world.

It is a snapshot, not a live virtual lookup.

- **FAM-FROZEN-EFFECTIVE.** Acquisition captures effective arms after
  inheritance, impl contributions, conditional applicability and shadowing for
  the owner/world.
- **FAM-FROZEN-INVENTORY.** Later publication does not add, remove or replace
  arms in the snapshot.
- **FAM-FROZEN-SELECTS.** Activation may still choose among captured arms
  using the ordinary least-arm route kernel.
- **FAM-FROZEN-NO-REDISPATCH.** Receiver subclass identity does not discover
  new implementations outside the captured set.
- **FAM-OWNER-BOUND.** Typed acquisition proves the receiver type accepted by
  the UnboundFrozenFamily is compatible with the snapshot owner/holders.
- **FAM-METHODFOR-ARM.** `methodFor<A,Sel>` uses `A` to identify one arm
  from the frozen snapshot and, after the separate implementation-authority
  check, returns an acquired `DynamicMethod` whose authority is limited to
  the requested exact `Sel`. Arm identification uses the unique least
  declared arm covering the *whole* static `A` pack, as specified by
  [callable reflection](callable-reflection.md). A caller that needs a typed exact
  handle uses `DynamicMethod.typed<H,Sel,F>()`; the compiler may refine this
  sequence when H/F are statically known. This keeps contravariant `S` and
  covariant `P` out of invariant exact-Method result positions. Snapshot
  activation itself may execute internally retained arms that are not
  individually acquirable.

## 11. FrozenFamily

```telos
native primitive class FrozenFamily<+P> is Function
  where P |= Protocol
{
  native spec -> FamilySpec
}
```

A FrozenFamily stores one hidden receiver plus a frozen UnboundFrozenFamily
snapshot.

Activation:

1. determines the exact selector from call shape/spec;
2. fixes `G`;
3. selects among the frozen admitted arms;
4. invokes the selected captured Method.

- **FAM-BOUND-SNAPSHOT.** FrozenFamily is frozen with respect to
  implementation discovery.
- **FAM-BOUND-ROUTE.** It may perform route selection among captured arms.
- **FAM-BOUND-NO-RECEIVER.** The bound receiver remains opaque.

This is distinct from BoundMethod, which contains one arm and never selects.

## 12. Frozen-family acquisition, erasure, and construction

Frozen-family acquisition is ordinary API rather than special operator syntax.

The erased runtime `Behavior` surface provides:

```telos
native frozenFamily(
  _ pattern: SelectorPattern,
) -> AnyFrozenFamily
```

A class object is itself the Behavior governing its instances. Therefore:

```telos
foo.class == Foo
Foo.class == <metaclass of Foo>
```

and the canonical typed instance-behavior acquisition is:

```telos
Foo.frozenFamily(#render(...))
```

When `Foo` and the pattern are statically known, the compiler refines that
ordinary API call to:

```text
UnboundFrozenFamily<Foo, PickOf<Foo,#render(...)>>
```

By contrast:

```telos
Foo.class.frozenFamily(#render(...))
```

operates on the metaclass behavior governing the class object `Foo`; it is not
an alternate spelling for reflecting `Foo`'s instance behavior.

`AnyFrozenFamily` is the standard erased frozen-family capability used when the
represented receiver domain and fragment are not statically retained. Erasure
does not create receiver or implementation authority.

Frozen families are general immutable dispatch capabilities, not
reflection-only snapshots. Standard construction APIs may therefore support
controlled composition, filtering, instrumentation, and testing. Conceptually:

```telos
let builder = Foo.frozenFamilyBuilder(#render(...))

builder.include(method)
builder.exclude(descriptor)
builder.instrument(descriptor, with: interceptor)

let frozen = builder.finish()
```

The exact builder ergonomics may evolve, but every retained executable arm must
already be authorized for inclusion; typed builders must preserve or prove
their resulting `S`/`P` contract; erased builders produce
`AnyFrozenFamily`; and `finish()` produces an immutable inventory.

- **FAM-FROZEN-API.** `Behavior.frozenFamily` is the canonical reflective acquisition API.
- **FAM-FROZEN-CLASS-OBJECT.** `Foo.frozenFamily(...)` reflects the behavior
  governing `Foo` instances; `Foo.class.frozenFamily(...)` reflects behavior
  governing the class object `Foo`.
- **FAM-FROZEN-REFINE.** Static behavior/pattern facts refine the erased result
  to precise `UnboundFrozenFamily<S,P>`.
- **FAM-FROZEN-CUSTOM.** Frozen inventories may be constructed by authorized
  builder/composition APIs and are not restricted to reflected snapshots.
- **FAM-FROZEN-ERASED.** `AnyFrozenFamily` deliberately erases static
  receiver/fragment information without granting new authority.

## 13. DynamicMethod and callable reflection

`DynamicMethod` is an **acquired exact implementation capability**, not the
unit stored in ordinary reflection tables. Its metadata view is a
`MethodDescriptor`.

```telos
native primitive class DynamicMethod is Object {
  native descriptor -> MethodDescriptor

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

The full descriptor/table/acquisition model is normative in
[callable-reflection.md](callable-reflection.md).

- DynamicMethod denotes one exact acquired
  implementation arm.
- **MTH-DYNAMIC-AUTHORITY.** Possession implies successful exact
  implementation-authority acquisition; a MethodDescriptor alone does not.
- **MTH-DYNAMIC-TYPED.** `typed` narrows the already-acquired capability to
  `Method<H,Sel,F>` after holder/route/type checks **and** a match
  against the acquired exact selector scope; `F` must be equivalent to the
  captured arm signature and `H` within its receiver domain
  (MTH-DYNAMIC-TYPED-EXACT, MTH-DYNAMIC-TYPED-RECEIVER in
  [callable-reflection.md](callable-reflection.md)). It does not acquire
  broader authority.
- Publication does not replace the captured
  implementation identity.

## 14. Method tables and descriptors

`MethodTable` stores `MethodDescriptor` observation data, never
`DynamicMethod` executable handles. Lookup/resolution use the ordinary route
kernel and return descriptor/selection data only.

A `UnboundFrozenFamily` internally retains the executable arm capabilities needed by
its frozen snapshot, including linked arms required by route semantics even when
their implementation declarations are not individually nameable. Its public
`methods` enumeration returns viewer-authorized
`PositionalPack<MethodDescriptor>` metadata.

See [callable-reflection.md](callable-reflection.md) for
`MethodDescriptor`, `MethodSelectionDescriptor`, `MethodResolution` and
runtime acquisition.

- Reflection tables grant no implementation
  authority.
- **FAM-FROZEN-DESCRIPTIVE.** Public snapshot enumeration is descriptive even
  though the snapshot internally carries executable authority.

## 15. Behavior acquisition

An arbitrary runtime `Behavior` is erased with respect to the represented
instance type. Its ordinary runtime surface therefore returns descriptors,
`DynamicMethod` after explicit checked acquisition, and erased
`AnyFrozenFamily` values. It does not expose generic
`method<S,...>` / `frozenFamily<S,...>` operations that let the caller invent
`S`.

When the compiler statically knows the represented class object and pattern, it may refine the same ordinary API acquisition. In particular:

```text
S.frozenFamily(pattern)
    : UnboundFrozenFamily<S, PickOf<S,pattern>>
```

when acquisition is authorized. Exact static acquisitions may likewise refine
to `Method<S,Sel,F>` after the same holder/route/authority proof, or can be
obtained from an already-typed UnboundFrozenFamily.

- Runtime Behavior cannot manufacture a caller-selected
  typed Method/UnboundFrozenFamily.
- Statically known behavior identity may refine a valid
  acquisition to the precise capability type.
- Static refinement never skips access/authority or
  route proof.


## 16. Compiler-owned `understands` and sealed `methodFor`

`understands` is not a root callable member. It is compiler-owned syntax:

```telos
x understands render(_)
x understands render(...)
```

Exact RHS designators use exact-then-rest surface resolution and may produce
`Understands<Sel>` flow evidence. Pattern RHS designators test for a required
matching fragment and may produce `UnderstandsPattern<P>` evidence. RHS
selector/pattern designators omit the ordinary `#` literal introducer in this
grammar position.

Runtime code that merely wants the observational answer uses
`SurfaceDescriptor.resolves` / `SurfaceDescriptor.matches`; those reflection
queries do not manufacture compiler flow evidence.

The sealed universal `methodFor(_)` remains an observational query:

```telos
methodFor(_ selector: Selector) -> Option<MethodDescriptor>
```

It returns one logical MethodDescriptor only when selector identity determines
one arm. Multi-arm entries require argument-aware MethodTable/DynamicRoute
resolution.

- **CALLABLE-UNDERSTANDS-INTRINSIC.** Flow narrowing relies on compiler-owned
  predicate semantics, never an overridable Bool-returning method.
- **CALLABLE-METHODFOR-DESCRIPTOR.** Root methodFor returns metadata, not an
  executable exact implementation capability.
- **CALLABLE-ROOT-PROXY.** On a proxy, understands and methodFor observe the
  generated proxy surface/logical arms, never the hidden target.


## 17. Authority categories

Authority semantics are normative in [authority.md](authority.md).

The important callable distinction is:

```text
Family / AssociatedFamily / Proxy / Proceed    operation authority
UnboundFrozenFamily                            frozen-family authority
Method / DynamicMethod         exact implementation authority
MethodDescriptor               no execution authority
```

Acquisition captures immutable provenance and later possession may exercise
only that bounded authority. Virtual invocation authority never implies
permission to freeze the implementation that happens to service the send.

- **CALLABLE-AUTHORITY-CATEGORIES.** Operation, snapshot and implementation
  authority are distinct.
- **CALLABLE-DESCRIPTOR-NO-AUTHORITY.** MethodDescriptor observation is not
  exact Method acquisition.
- **FAM-AUTHORITY-NO-EXPAND.** Binding, wrapping or possession cannot enlarge
  captured authority.


## 18. World and freezing rules

World lifetime and publication compatibility are normative in
[worlds.md](worlds.md).

- live Family/DynamicFamily activation starts a fresh send in the latest world;
- Method/BoundMethod/DynamicMethod retain one acquired implementation identity;
- UnboundFrozenFamily/FrozenFamily retain a frozen snapshot inventory;
- ordinary sends executed inside frozen implementations remain live;
- every newer world observable by an existing typed capability must satisfy
  `WORLD-PROOF-STABLE`.

- **CALLABLE-LIVE.** Live family activation uses a fresh current world.
- **CALLABLE-EXACT-FROZEN.** Exact handles retain implementation identity.
- **CALLABLE-FROZEN-INVENTORY.** Snapshot families retain arm inventory.
- **CALLABLE-WORLD-PROOF.** Live typed activation cannot lose a persistent proof
  solely because a newer world was published.


## 19. Proxies and callable reflection

A generated proxy is itself an ordinary behavior-bearing object.

Therefore callable acquisition/reflection on a proxy observes the proxy:

- `proxy.class` is the generated proxy behavior;
- `proxy understands render(_)` resolves against generated exact/rest proxy
  entries;
- `proxy.methodFor(selector)` returns the one logical generated
  MethodDescriptor only when the selector determines one arm;
- `proxy.class.methods/effectiveMethods` enumerate safe logical generated
  MethodDescriptors, not physical route trampolines;
- a live Family bound to the proxy activates through its generated entry
  trampolines;
- a UnboundFrozenFamily snapshot acquired from the proxy freezes its authorized
  logical generated arms;
- reflection never substitutes the hidden target's descriptor or executable
  Method capability.

- **CALLABLE-PROXY-SELF.** Reflection/acquisition acts on the proxy capability,
  not its hidden target.
- **CALLABLE-PROXY-NO-UNWRAP.** No family/method API recovers proxy target,
  interceptor or continuation state.
- **CALLABLE-PROXY-ROUTE.** A live family activation on a proxy follows the same
  interception/transformation path as direct send syntax.

## 20. Function root and erased callable boundary

`Function` is the operational root for first-class callable values.
Typed subclasses derive their callable contract from their own parameters
rather than inheriting an untyped universal signature.

An explicitly erased Function value is the checked boundary specified by
[checked-boundaries.md](checked-boundaries.md). The runtime recovers the
concrete callable contract carried by the function value, validates arguments,
invokes the concrete capability semantics without secondary untyped redispatch,
and validates the caller result.

- **FUNC-TYPED-SUBCLASS.** BoundMethod/Family/FrozenFamily activation is
  typed by their specific contracts.
- **FUNC-ERASED-CHECKED.** Erased Function activation is an explicit checked
  boundary; it does not justify Dynamic inside the typed subclasses.
- **FUNC-NO-DOUBLE-DISPATCH.** Calling a typed callable capability does not
  first route through an untyped `Function#call` and then re-dispatch.

## 21. Reflection safety

Callable reflection safety and descriptor shapes are normative in
[callable-reflection.md](callable-reflection.md); authority provenance is
normative in [authority.md](authority.md).

Observation may expose selectors, declaration routes, callable signatures,
holder descriptors, implementation kind, const/final metadata, attributes and
snapshot membership. It does not expose implementation authority, bound
receivers, closure environments, proxy targets/interceptors or continuation
captures.

- **CALLABLE-REFLECTION-DESCRIPTIVE.** Ordinary reflection is observational.
- **CALLABLE-REFLECTION-NO-TOKEN.** Reflection never exposes an authority token
  or turns metadata into an executable handle.


## Invariants

| ID | Statement |
|---|---|
| CALLABLE-CAPABILITY | first-class callable values carry explicit typed authority |
| CALLABLE-VARIANCE-FRAGMENT | family/snapshot fragments are covariant |
| CALLABLE-VARIANCE-RECEIVER | unbound receiver domains are contravariant |
| CALLABLE-VARIANCE-EXACT-INVARIANT | exact implementation handles are invariant |
| FAM-FRAGMENT | typed families are indexed by protocol fragments |
| FAM-RESTRICT-COVERAGE | restriction proves ordinary open required coverage and acquired scope |
| FAM-RESTRICT-CLOSED | restriction confines all activation and observation to the retained domain |
| FAM-RESTRICT-AUTHORITY | restriction cannot reacquire receiver authority |
| FAM-RESTRICT-LIVE | restriction retains live dispatch and proof stability |
| FAM-RESTRICT-RESULT | the effective fragment satisfies the promised closed result |
| FAM-VIRTUAL | live Family activation is an ordinary send |
| FAM-LIVE-WORLD | every live activation captures a fresh current world |
| FAM-NO-SEARCH | activation does not redo selector-pattern acquisition |
| FAM-UNBOUND | UnboundFamily binding remains virtual/live |
| FAM-DYNAMIC-BOUNDARY | DynamicFamily is a checked Dynamic boundary |
| MTH-ONE-ARM | Method denotes one exact implementation arm |
| MTH-INSTANTIATED | Instantiated is the one-entry Accepts specialization of a captured arm |
| MTH-EXACT-ENTRY | Method invocation never redispatches |
| MTH-FROZEN | Method implementation identity survives later publication |
| FAM-FROZEN-EFFECTIVE | UnboundFrozenFamily captures effective arms |
| FAM-FROZEN-INVENTORY | snapshot arm inventory does not change |
| FAM-FROZEN-SELECTS | frozen families may least-arm select among captured arms |
| MTH-DYNAMIC-TYPED | DynamicMethod narrows to Method only after checks |
| CALLABLE-AUTHORITY-CATEGORIES | operation/snapshot/implementation authority are distinct |
| FAM-AUTHORITY-NO-EXPAND | possession cannot widen captured authority |
| CALLABLE-PROXY-SELF | proxy reflection observes proxy stubs, not hidden target methods |
| FUNC-ERASED-CHECKED | erased Function activation is an explicit checked boundary |
