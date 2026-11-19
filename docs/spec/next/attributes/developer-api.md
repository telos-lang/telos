# Attribute developer API

Status: **candidate normative specification for Telos NEXT**, 2026-11-19.

This document gives the complete proposed source-facing API used by attribute authors. The declarations are specification source: compiler/runtime implementations may use specialized internal representations as long as they preserve these types and laws.

## 1. Marker and target evidence

```telos
/// Marker for values that may be attached with @name syntax.
trait Attribute {}

/// Compiler-derived evidence that Target may own hidden receiver-local state.
/// User code cannot provide this conformance.
intrinsic trait StatefulLayoutTarget<S> {}

/// Compiler-derived evidence that a target exposes replaceable physical
/// storage for a logical value T.
intrinsic trait StorageLayoutTarget<S, T> {}

/// Canonical declaration target.
intrinsic data DeclarationTarget<T> internal()

/// Canonical identity-bearing class declaration target.
intrinsic data ClassTarget<T> internal()

/// Canonical data declaration target.
intrinsic data DataTarget<T> internal()

/// One existing declared callable arm. C is canonical ArmOf<S> evidence.
intrinsic data CallableTarget<S, C> internal()
  where C |= ArmOf<S>
{
  const native selector -> Selector
  const native owner -> TypeDescriptor
}

/// Existing getter arm with exact logical result T.
intrinsic data GetterTarget<S, C, T> internal(
  callable: CallableTarget<S, C>,
)
  where C |= ArmOf<S>,
        C::Arguments == Pack<>,
        C::Result == T

/// Existing mutable property. Getter and setter are already declarations.
intrinsic data MutablePropertyTarget<S, G, W, T> internal(
  getter: CallableTarget<S, G>,
  setter: CallableTarget<S, W>,
  storage: Option<StorageTarget<S, T>>,
)
  where G |= ArmOf<S>,
        W |= ArmOf<S>,
        G::Arguments == Pack<>,
        G::Result == T,
        W::Arguments == Pack<T>

/// Physical storage backing one already-declared logical property/component.
intrinsic data StorageTarget<S, T> internal()

/// An existing bodyless callable explicitly awaiting an implementation.
intrinsic data PendingCallableTarget<S, C> internal(
  callable: CallableTarget<S, C>,
)
  where C |= ArmOf<S>
```

`CallableTarget` is declaration/arm identity, not a runtime `MethodDescriptor`. Its constructor is internal so source cannot forge a target.

## 2. Hidden layout slots

```telos
/// Receiver-relative hidden physical state owned by one attribute application.
native primitive class LayoutSlot<S, T> is Object {
  native get(_ receiver: S) -> T
  native set(_ receiver: S, _ value: T) -> Void

  native getOrInit(
    _ receiver: S,
    _ initializer: () -> T,
  ) -> T
}

/// The same slot bound by the runtime to the receiver of the current
/// attribute-mediated invocation. It does not reveal that receiver.
native primitive class BoundLayoutSlot<T> is Object {
  native get -> T
  native set(_ value: T) -> Void
  native getOrInit(_ initializer: () -> T) -> T
}
```

A `LayoutSlot` has no selector, field name, component identity, reflection-visible value member, or user-observable offset. The compiler may scalarize, inline, co-locate, lazily allocate, or otherwise optimize it.

## 3. Storage representation

Representation-changing attributes operate through an existing `StorageTarget`.

```telos
/// Runtime access to one physical storage cell. The cell is not a Telos field.
native primitive class StorageCell<P> is Object {
  native load -> P
  native store(_ value: P) -> Void
}

/// Maps logical T to a physical representation while preserving the logical
/// getter/setter contract. Physical is never added to the public surface.
trait StorageRepresentation<T> {
  type Physical

  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Void
}

/// Opaque record returned after storage replacement.
intrinsic data PhysicalStorage<S, T, R> internal()
  where R |= StorageRepresentation<T>
```

A storage adapter must preserve the logical value domain. It cannot change a property's source type from `T` to `R::Physical`.

## 4. Existing implementation transformation

```telos
/// Runtime frame for a wrapper around exactly one existing declared arm.
native primitive class ImplementationInvocation<S, C> is Object
  where C |= ArmOf<S>
{
  native receiver -> S
  native arguments -> C::Arguments

  native proceed() -> C::Result
  native proceed(with arguments: C::Arguments) -> C::Result
}

/// Typed wrapper for one existing callable contract.
trait ImplementationTransform<S, C>
  where C |= ArmOf<S>
{
  invoke(_ invocation: ImplementationInvocation<S, C>) -> C::Result
}
```

`ImplementationInvocation` is distinct from proxy `Invocation<S, Site, Arm>`. It is owner-side implementation machinery, so it may expose the exact receiver. It never grants third-party proxy unwrapping authority.

## 5. Providing a body for an existing declaration

```telos
/// Runtime frame for an attribute-supplied implementation. There is no
/// proceed operation because the target declaration has no prior body.
native primitive class DerivedInvocation<S, C> is Object
  where C |= ArmOf<S>
{
  native receiver -> S
  native arguments -> C::Arguments
}

trait ImplementationBody<S, C>
  where C |= ArmOf<S>
{
  invoke(_ invocation: DerivedInvocation<S, C>) -> C::Result
}
```

Body provision is legal only for `PendingCallableTarget<S,C>`. The source declaration fixes `C` before the provider is evaluated.

## 6. Layout planning

```telos
intrinsic data LayoutPlan<Target> internal()

native primitive class LayoutContext<S, Target> is Object {
  /// Hidden receiver-local state. Available only for targets carrying
  /// compiler-derived StatefulLayoutTarget<S> evidence.
  native reserve<T>(_ key: Symbol) -> LayoutSlot<S, T>
    where Target |= StatefulLayoutTarget<S>

  /// Replace physical backing for an existing logical storage target.
  native represent<T, R>(
    _ storage: StorageTarget<S, T>,
    using representation: R,
  ) -> PhysicalStorage<S, T, R>
    where Target |= StorageLayoutTarget<S, T>,
          R |= StorageRepresentation<T>

  /// Wrap one existing implementation without changing C.
  native transform<C, X>(
    _ callable: CallableTarget<S, C>,
    using transformer: X,
  ) -> Void
    where C |= ArmOf<S>,
          X |= ImplementationTransform<S, C>

  /// Supply the body of one existing bodyless declaration.
  native provide<C, B>(
    _ callable: PendingCallableTarget<S, C>,
    using body: B,
  ) -> Void
    where C |= ArmOf<S>,
          B |= ImplementationBody<S, C>

  native finish -> LayoutPlan<Target>
}

/// Ordinary user-implementable trait with compiler-recognized staging.
trait LayoutDerive<S, Target> |= Attribute {
  derive(
    _ target: Target,
    _ context: LayoutContext<S, Target>,
  ) -> LayoutPlan<Target>
}
```

The compiler invokes `LayoutDerive.derive` only during declaration formation. A plan is declarative/frozen output; the context is the only authority to request layout or implementation effects.

## 7. Dynamic behavior

Dynamic behavior reuses the accepted typed interception protocol rather than defining an untyped decorator call path.

```telos
intrinsic data DynamicPlan<S, C> internal()
  where C |= ArmOf<S>

native primitive class DynamicContext<S, C> is Object
  where C |= ArmOf<S>
{
  /// Binds a layout slot owned by this exact attribute application to the
  /// receiver of future mediated calls without exposing the receiver through
  /// proxy Invocation.
  native boundLayout<T>(_ key: Symbol) -> BoundLayoutSlot<T>

  /// Install a typed interceptor for this exact callable target.
  native intercept<I>(_ interceptor: I) -> DynamicPlan<S, C>
    where I |= Intercept<S>
}

trait DynamicBehavior<S, C> |= Attribute
  where C |= ArmOf<S>
{
  bind(
    _ target: CallableTarget<S, C>,
    _ context: DynamicContext<S, C>,
  ) -> DynamicPlan<S, C>
}
```

Runtime delivery uses the accepted:

```telos
trait Intercept<S> {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

The dynamic context associates that generic handler with one exact declared target. The handler cannot widen `S`, forge `Arm`, replace `Site`, change route generic arguments, or fabricate an unchecked `Arm::Result`.

### Class-wide mediation

A class-level dynamic attribute may opt into the whole **existing interceptable surface** using a distinct context:

```telos
intrinsic data DynamicClassPlan<S> internal()

native primitive class DynamicClassContext<S> is Object {
  native boundLayout<T>(_ key: Symbol) -> BoundLayoutSlot<T>
  native interceptAll<I>(_ interceptor: I) -> DynamicClassPlan<S>
    where I |= Intercept<S>
}

trait DynamicClassBehavior<S> |= Attribute {
  bindClass(
    _ target: ClassTarget<S>,
    _ context: DynamicClassContext<S>,
  ) -> DynamicClassPlan<S>
}
```

`interceptAll` ranges only over the already-admitted interceptable arms of `S`. It cannot make a previously missing selector understood.

## 8. Registration

Registration is separate from behavior mutation. It lets frameworks discover existing declarations without installing methods.

```telos
intrinsic data Registration<K, S, C, M> internal(
  key: K,
  target: CallableTarget<S, C>,
  metadata: M,
)
  where C |= ArmOf<S>

intrinsic data RegistrationPlan<Target> internal()

native primitive class RegistrationContext<Target> is Object {
  /// K is a statically reduced framework key value. The framework owns its
  /// key semantics; publication stores canonical static key identity.
  native publish<K, S, C, M>(
    _ key: K,
    _ target: CallableTarget<S, C>,
    metadata: M,
  ) -> Void
    where C |= ArmOf<S>

  native finish -> RegistrationPlan<Target>
}

trait RegistrationDerive<Target> |= Attribute {
  register(
    _ target: Target,
    _ context: RegistrationContext<Target>,
  ) -> RegistrationPlan<Target>
}
```

Framework-specific registration keys and metadata should themselves be typed `data`. A runtime registry may erase heterogeneous entries only at a checked boundary; the registration product retains the canonical callable target and contract metadata.
## 9. Passive metadata

A passive attribute needs no protocol beyond `Attribute`:

```telos
data column(name: String)
impl Attribute for column {}

data jsonName(name: String)
impl Attribute for jsonName {}
```

Reflection and derivation consumers may query these values, but the values themselves acquire no compiler mutation authority.

## 10. Capability table

| API | Authority | Can create members? | Runtime execution? |
|---|---|---:|---:|
| `Attribute` | attachment/metadata | no | optional reflection materialization |
| `LayoutContext.reserve` | hidden class state | no | state later exists at runtime |
| `LayoutContext.represent` | physical storage representation | no | adapter load/store |
| `LayoutContext.transform` | wrap existing body | no | yes |
| `LayoutContext.provide` | fill existing bodyless declaration | no | yes |
| `DynamicContext.intercept` | bind typed interceptor to existing target | no | yes |
| `DynamicClassContext.interceptAll` | bind typed interceptor to existing surface | no | yes |
| `RegistrationContext.publish` | emit registry entry for existing target | no | framework-dependent |

## 11. API invariants

| ID | Rule |
|---|---|
| ATTR-API-NO-DEFINE | no public attribute context exposes `defineMethod`, `addRoute`, `addField`, `addComponent` or `addConformance` |
| ATTR-API-ARM-TYPED | callable implementation APIs are indexed by canonical `ArmOf<S>` evidence |
| ATTR-API-RESULT | transforms/providers return exactly `C::Result` |
| ATTR-API-ARGS | transforms/providers receive exactly `C::Arguments` |
| ATTR-API-PENDING | a provider requires a compiler-created pending target |
| ATTR-API-RECEIVER-OPAQUE | dynamic proxy-style interception does not expose hidden target receiver authority |
| ATTR-API-BOUND-SLOT | receiver-relative dynamic state is reached through a bound slot capability |
| ATTR-API-REGISTRATION | registration refers to an existing target and never changes dispatch |
| ATTR-API-STATEFUL-CLASS | receiver-local hidden mutable state requires compiler evidence that the target admits identity-bearing state |
