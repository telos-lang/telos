# WIP — protocols, callable families, and typed interception

**Targets:**

- `packages/universe/src/callable/dispatch.telos`
- `packages/universe/src/callable/family.telos`
- `packages/universe/src/callable/unbound_family.telos`
- `packages/universe/src/callable/associated_family.telos`
- `packages/universe/src/callable/spec.telos`
- `packages/universe/src/callable/function.telos` (`Proceed` only)

**Status:** first production-shaped draft with parser/source-surface blockers

## `Protocol`

### Module-level editorial direction

The current `dispatch.telos` module comment begins with call-key identities, compiler-derived evidence, forbidden source `impl`s, semantic-layer ownership, and parser limitations. Those are important implementation/spec facts, but they are a poor first contact for developers.

Recommended public module opening:

````telos
//! Typed callable surfaces, dispatch evidence, and interception contexts.
//!
//! Protocols describe callable surfaces. Compiler-derived dispatch traits
//! preserve the exact selector, generic arguments, argument pack, and result
//! facts needed by generic call and interception APIs.
````

### `Protocol`

````telos
/// Describes a typed callable surface.
///
/// A protocol represents a set of selectors together with the call contracts
/// admitted for those selectors. It is used to type callable-family
/// capabilities, protocol/surface transformations, interception, and other
/// APIs that operate over behavior structurally rather than by nominal class.
///
/// Protocol projections can close or open an extension tail, retain only
/// required entries, select entries by selector pattern, or transform
/// arguments and results while preserving the corresponding call contracts.
export trait Protocol {}
````

### BLOCK-C1 — ratified `intrinsic trait` spelling is not parsed

The current source explicitly says these traits are semantically compiler-derived but are written as ordinary `trait` because the parser does not yet support the ratified `intrinsic trait` spelling.

Public Telosdoc should not tell users they may implement these compiler-derived evidence traits merely because the temporary source spelling is `trait`. Before production migration, decide whether:

1. parser support for `intrinsic trait` lands first; or
2. Telosdoc must explicitly say “compiler-derived; user conformances are not permitted” until syntax catches up.

That restriction is user-visible and therefore belongs in documentation if the source spelling remains ordinary `trait`.

---

## Core evidence vocabulary

These traits are advanced, but generic dispatch/interception users need precise short definitions.

### `Behavioral`

````telos
/// Compiler-derived type-level access to a behavior-bearing type's callable
/// surfaces.
///
/// `Surface` is the viewer-relative instance surface. `Associated` is the
/// distinct associated (`::`) callable surface.
export trait Behavioral {
  type Surface
  type Associated
}
````

### `CallShape`

````telos
/// Describes one monomorphic callable contract.
export trait CallShape {
  /// Complete positional-and-labeled argument pack accepted by the call.
  type Arguments: CompletePack<Type>

  /// Result type produced by the call.
  type Result
}
````

### `Responds`, `Understands`, `Accepts`, `Applies`

````telos
/// Proves that `S` declares the exact selector `Sel`.
export trait Responds<Sel: Selector> {
  type Route
}

/// Proves that `S` accepts exact selector `Sel`, including through a
/// compatible symbolic-rest declaration.
export trait Understands<Sel: Selector> {
  type Route
}

/// Proves that `S` accepts `Sel` after fixing route-generic arguments `G`.
export trait Accepts<Sel: Selector, G: PositionalPack<Type>> {
  type Route
}

/// Proves that the fixed route for `Sel` and `G` covers complete argument
/// pack `A`.
export trait Applies<Sel: Selector, G: PositionalPack<Type>, A: CompletePack<Type>> {
  type Route: CallShape
}
````

These comments intentionally define the progression rather than repeating compiler derivation mechanics.

### `CallKey` / `CallSite` / `Call`

````telos
/// The canonical identity of one statically valid call application.
///
/// A call key records the surface, exact selector, already-fixed route
/// generics, and complete caller argument pack of a proven call.
export intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>,
>

/// Common projection interface for a represented call site on surface `S`.
///
/// `CallSite` exposes the exact selector, fixed generics, caller argument pack,
/// and result contract. A `CallSite` may describe either a statically proven
/// call or a checked runtime boundary; the trait alone is not proof that the
/// call was statically admitted.
export trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Pack: CompletePack<Type>
  type Arguments: CompletePack<Type>
  type Result
}

/// Marks a call site whose call contract is statically proven against `S`.
export trait Call<S> |= CallSite<S> {}
````

`CallSite` versus `Call` is a crucial distinction and should remain explicit in Telosdoc.

### `ArmOf` / `Intercepted`

````telos
/// Describes one instantiated declared call arm on surface `S`.
///
/// `ArmOf` identifies the declared argument/result contract of an admitted arm
/// without claiming that runtime dispatch selected it for a particular call.
export trait ArmOf<S> |= CallSite<S> {}

/// Marks an instantiated arm that was selected for the current intercepted
/// call.
export trait Intercepted<S> |= ArmOf<S> {}
````

Do not include `FINAL-INHERITANCE-ONLY` or arm-key representation details in these public comments.

---

## `FamilySpec` and `DispatchSide`

````telos
/// Identifies which callable surface a family specification targets.
export intrinsic data DispatchSide {
  /// Instance/dot-dispatch behavior.
  Instance

  /// Associated or class-side behavior.
  Class
}

/// Describes the selector domain and dispatch side retained by a callable
/// family capability.
export intrinsic data FamilySpec(
  /// Selector pattern describing the admitted selector domain.
  pattern: SelectorPattern,

  /// Dispatch side targeted by this family.
  side: DispatchSide,
)
````

`DispatchSide::Class` should be cross-checked against the dedicated associated-family model: AssociatedFamily is *not* merely a receiver-bound class-side Family. If the name “Class” is historical shorthand for an associated surface, the documentation should say that precisely or the enum should eventually be renamed.

---

## `Family<P>`

### Module comment

````telos
//! Live receiver-bound callable-family capabilities.
//!
//! [`Family<P>`] captures one receiver and a typed selector-domain capability.
//! Each activation performs ordinary live dispatch rather than invoking a
//! frozen method implementation.
````

### Declaration comment

````telos
/// A live callable capability over selector fragment `P`, bound to one receiver.
///
/// A `Family<P>` captures a receiver and the callable operations admitted by
/// protocol fragment `P`. Activating the family performs a normal live send to
/// that receiver, including ordinary route selection.
///
/// The family therefore captures **operation capability and receiver**, not one
/// frozen method implementation.
///
/// ## Family versus `Method`
///
/// A [`Method`] represents one acquired exact implementation arm. A `Family`
/// represents a live virtual capability: later behavior changes that are
/// visible to the receiver remain visible when the family is activated.
///
/// ## Restriction
///
/// `restrict<Q>()` can form a narrower closed capability from the already
/// acquired family. Restriction does not inspect the hidden receiver again and
/// cannot grant selectors that were outside the original capability.
export primitive class Family<+P> is Function
  where P |= Protocol
{
  ...
}
````

### `spec`

````telos
/// Returns the effective selector-domain specification retained by this family.
native spec -> FamilySpec
````

### Exact/pattern reflection — source correction required

The runtime already represents these observations as optional alternatives. The source-facing shape should match that behavior:

````telos
/// Returns the exact selector retained by this family, when the capability is
/// exact-selector scoped.
native selector -> Option<Selector>

/// Returns the selector pattern retained by this family, when the capability
/// is pattern scoped.
native pattern -> Option<SelectorPattern>

/// Returns whether this family is exact-selector scoped.
native isExact -> Bool
````

Current Universe source declares non-optional `selector -> Selector` and `pattern -> SelectorPattern`, but the native implementation returns `None` for the opposite case. The source signatures must be corrected before these comments are promoted.

### `restrict`

````telos
/// Returns a live family restricted to the required closed surface of `Q`.
///
/// The restriction is proven from the capability already held by this family;
/// it does not reacquire behavior from the hidden receiver and never widens
/// authority.
native restrict<Q>() -> Family<Q::Closed>
  where Q |= Protocol,
        P <: Q::Requirements::Open
````

### Dynamic activation conveniences

`get`, `set`, and `value` are runtime/erased activation conveniences. Keep their comments compact and tie them to the required getter/setter call shape; exact/pattern reflection is documented separately above.

### BLOCK-C2 — confirmed source/runtime result-type mismatch

The runtime check is complete: exact families return `Some(selector)`/no pattern, while pattern families return no selector/`Some(pattern)` at the primitive level. The non-optional Universe signatures are therefore stale.

**Required production correction:** make `selector` and `pattern` optional (or replace them with an equivalent explicit exact/pattern reflection shape). The WIP above uses the straightforward `Option` form.

---

## `UnboundFamily<S, P>`

````telos
/// A live callable-family capability awaiting a receiver of type `S`.
///
/// `UnboundFamily<S, P>` retains the acquired selector fragment and capability
/// but does not retain a receiver. Binding supplies only the receiver; it does
/// not freeze an implementation or repeat selector-pattern acquisition.
///
/// Activation after binding remains ordinary live dispatch.
export primitive class UnboundFamily<-S, +P> is Object
  where P |= Protocol
{
  /// Returns the retained family specification.
  native spec -> FamilySpec

  /// Binds this capability to `receiver`.
  native bind(_ receiver: S) -> Family<P>
}
````

Do not call `UnboundFamily` a runtime `Function`: the authoritative callable model explicitly says contextual callable conversion does not change its runtime representation category.

---

## `AssociatedFamily<P>`

### Module comment

````telos
//! First-class callable capabilities over associated (`::`) surfaces.
//!
//! [`AssociatedFamily`] retains an associated owner and typed associated
//! selector fragment without synthesizing an instance receiver.
````

### Declaration comment

````telos
/// A complete callable capability over an associated (`::`) surface.
///
/// An `AssociatedFamily<P>` retains its associated owner, selector-domain
/// specification, and typed associated protocol fragment `P`. It has no hidden
/// instance receiver.
///
/// Associated activation is distinct from ordinary dot dispatch on a class
/// object. Constructors, data cases, singleton getters, and other associated
/// operations keep their associated-call semantics.
///
/// ## When to use
///
/// Use an `AssociatedFamily` when an associated callable operation must be
/// passed, stored, or invoked later as a first-class capability.
///
/// A getter-shaped associated capability is distinct from the getter's value:
/// acquiring the capability does not eagerly fetch the associated value.
export primitive class AssociatedFamily<+P> is Function
  where P |= Protocol
{
  ...
}
````

### `owner`

````telos
/// Returns the canonical semantic type descriptor of the associated owner.
native owner -> TypeDescriptor
````

### `spec`

````telos
/// Returns the selector-domain specification retained by this associated
/// capability.
native spec -> FamilySpec
````

### Getter-shaped access

````telos
/// Activates a getter-shaped associated capability.
native get() -> Dynamic

/// Returns the value of a getter-shaped associated capability.
native value -> Dynamic
````

Do not describe AssociatedFamily as “class-side Family.” The associated-family specification explicitly keeps associated `::` lookup separate from instance/dot dispatch, including dot dispatch on a class object.

---

## `Invocation<S, Site, Arm>`

### Declaration comment

````telos
/// The typed context for one intercepted call.
///
/// `Invocation` exposes both the initiating caller contract (`Site`) and the
/// actual declared arm selected for the call (`Arm`). These may carry different
/// argument/result precision while referring to the same exact selector and
/// already-fixed route-generic arguments.
///
/// An invocation provides checked access to the selected-arm arguments and
/// controlled ways to continue or redirect the operation.
///
/// `Invocation` values are supplied by the interception mechanism; source code
/// does not construct them or choose their `Site`/`Arm` indices.
export primitive class Invocation<
  S,
  Site |= CallSite<S>,
  Arm |= Intercepted<S>
> is Object {
  ...
}
````

### `arguments` / `message`

````telos
/// Returns the already-evaluated arguments viewed at the selected arm's
/// declared argument contract.
native arguments -> Arm::Arguments

/// Returns a first-class message view using the initiating caller's argument
/// and result contract.
native message -> Message<Selector, Site::Arguments, Site::Result>
````

This caller-vs-arm distinction is important and should not be flattened.

### `selector` / `typeArguments`

````telos
/// Returns the exact selector of the initiating call.
selector -> Selector

/// Returns the route-generic arguments already fixed for the initiating call.
native typeArguments -> PositionalPack<TypeDescriptor>
````

### `proceed`

````telos
/// Starts a fresh live send to the original target with the captured
/// selected-arm arguments.
native proceed() -> Arm::Result

/// Starts a fresh live send to the original target with replacement arguments
/// checked by the selected arm's contract.
native proceed(with arguments: Arm::Arguments) -> Arm::Result
````

### `forward`

````telos
/// Redirects the selected operation to `target` as a fresh live send.
///
/// The explicit target must be usable under ordinary authority available for
/// that target; forwarding does not transfer hidden authority for the original
/// intercepted receiver.
native forward(to target: S) -> Arm::Result
````

The replacement-argument overload follows the same rule.

### `continuation`

````telos
/// Returns a repeatable first-class continuation for the selected source arm.
///
/// Each invocation starts a new live target send. The continuation may escape
/// the interception handler.
native continuation -> Proceed<S, Arm>
````

---

## `Proceed<S, Arm>`

````telos
/// A repeatable first-class continuation for one declared source arm.
///
/// Each call starts a fresh live target send with the retained exact selector
/// and already-fixed route-generic arguments. The target may select a more
/// specific compatible arm at that later activation.
///
/// A `Proceed` may be called zero or more times and may escape the handler that
/// produced it.
export primitive class Proceed<S, Arm |= ArmOf<S>> is Function {
  /// Starts a fresh target send with `arguments`.
  native call(with arguments: Arm::Arguments) -> Arm::Result
}
````

---

## `Intercept<S>`

````telos
/// Handles calls intercepted on surface `S`.
///
/// The handler is generic over the initiating call site and the actual
/// selected arm. It must return a value satisfying that selected arm's result
/// contract.
export trait Intercept<S> {
  intercept<Site |= CallSite<S>, Arm |= Intercepted<S>>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
}
````

Do not teach compiler proof machinery here. The useful public fact is that the handler receives typed selected-arm context and cannot return an unrelated erased value.

---

## `Transformation` / `TransformSend`

These are advanced and should remain more formal, but entry-point comments should still explain the concept before mapping/provenance details.

````telos
/// The typed context for one call intercepted through a uniformly transformed
/// callable surface.
///
/// The exposed arm describes the mapped caller-facing contract while its
/// retained source-arm provenance provides the contract used by `proceed` and
/// explicit forwarding.
export class Transformation<S, FA: Type -> Type, FR: Type -> Type, Site, ExposedArm>
  is Object
  where ...
{
  ...
}

/// Handles calls whose source surface `S` has arguments mapped by `FA` and
/// results mapped by `FR`.
export trait TransformSend<S, FA: Type -> Type, FR: Type -> Type> {
  ...
}
````

## Deliberate omissions from public entry-point docs

- semantic-layer evidence production;
- VM authentication of family restriction;
- dispatch-world object representation;
- hidden receiver storage;
- internal authority tokens;
- call-key/arm-key interning;
- invariant IDs such as `XFORM-*`, `FAM-*`, `INT-*`, and `FINAL-INHERITANCE-ONLY`.

The observable consequences—live versus frozen activation, non-widening restriction, selected-arm typing, repeatable continuation, and forwarding authority—*are* documented.

## Review flags

- `BLOCK-C1`: resolve ordinary `trait` spelling versus compiler-derived intrinsic evidence semantics.
- `BLOCK-C2`: define `Family.selector` behavior for non-exact families.
- `CHECK-DISPATCH-SIDE`: reconcile `DispatchSide::Class` terminology with the distinct AssociatedFamily/associated-surface model.
- `CHECK-PROTOCOL-PROJECTIONS`: ensure `Closed`, `Open`, `Requirements`, `Pick`, `MapArguments`, and `MapResults` are actually exposed/documentable through the current compiler even though no source members appear in the empty `Protocol` body.
- `CHECK-FAMILY-DYNAMIC-MEMBERS`: verify `get`, `set`, and `value` failure/call-shape behavior before expanding their docs.
- `CHECK-INVOCATION-MESSAGE-SEL`: current source returns `Message<Selector,...>` rather than `Message<Site::Sel,...>` shown in the spec; determine whether this is intentional erasure or incomplete precision.
- `CHECK-ARMOF-MAPPED`: current source declares `MappedArmOf.Source: Intercepted<S>` whereas the authoritative typed-dispatch prose describes source provenance as `ArmOf<S>` in places. Reconcile before documenting the associated type precisely.
- `NO-AUTHORITY-TOKEN-JARGON`: explain what users can/cannot do, not how hidden authority is encoded.