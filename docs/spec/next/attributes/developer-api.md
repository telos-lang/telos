# Attribute developer API

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

This document defines the complete proposed attribute-author API. The source
spelling uses current Telos declaration syntax. The capability types/protocols
themselves are new compiler intrinsics unless identified as existing.

Privileged hooks record effects directly into a scoped compiler transaction
and return `Unit`; there are no public `*Plan` result values or
`context.finish`. The staging semantics are defined by
[staging-and-const.md](staging-and-const.md).

## 1. Existing marker

The current `next` Universe already provides:

```telos
export trait Attribute {}
```

No new attribute root class is introduced.

## 2. Why declaration targets do not use `ArmOf<S>`

Accepted dispatch evidence such as `ArmOf<S>` is indexed by an admitted
**surface S** and, at runtime, by fixed route generic arguments. Attribute
installation instead happens on a source declaration before any particular
caller surface or runtime selected-arm event exists.

The developer API therefore separates:

```text
declaration-time target identity
    nominal receiver/owner R
    declared argument Pack A
    declared result Out
    declaration/route-arm identity

runtime dispatch evidence
    caller surface S
    Site |= CallSite<S>
    Arm  |= Intercepted<S>
```

This avoids assigning physical layout to a structural protocol surface and
allows one decorated declaration to be reached through multiple valid caller
surfaces.

## 3. Canonical declaration targets

```telos
intrinsic data DeclarationTarget<T> internal()
intrinsic data ClassTarget<R> internal()
intrinsic data DataTarget<D> internal()

/// One already-declared callable arm/schema.
///
/// A is the declaration's complete parameter Pack in its own generic context.
/// Out is its declared result type. For a generic method A/Out may mention the
/// method's symbolic generic parameters; the target still denotes the one
/// canonical source arm rather than a runtime selected-arm event.
intrinsic data CallableTarget<
  R,
  A: CompletePack<Type>,
  Out,
> internal()

impl<R, A: CompletePack<Type>, Out> CallableTarget<R, A, Out> {
  const native selector -> Selector
  const native owner -> TypeDescriptor
}

/// Existing zero-slot getter.
intrinsic data GetterTarget<R, T> internal()

impl<R, T> GetterTarget<R, T> {
  const native selector -> Selector
  const native owner -> TypeDescriptor
}

/// Existing zero-argument Method, distinct from a Getter selector.
intrinsic data NullaryMethodTarget<R, Out> internal()

impl<R, Out> NullaryMethodTarget<R, Out> {
  const native selector -> Selector
  const native owner -> TypeDescriptor
  const native resultType -> TypeDescriptor
}

/// Existing one-positional-argument Method.
intrinsic data UnaryMethodTarget<R, A, Out> internal()

impl<R, A, Out> UnaryMethodTarget<R, A, Out> {
  const native selector -> Selector
  const native owner -> TypeDescriptor
  const native argumentType -> TypeDescriptor
  const native resultType -> TypeDescriptor
}

/// Existing setter belonging to a T-valued mutable property.
intrinsic data SetterTarget<R, T> internal()

/// Physical backing for one existing logical class property/data component.
intrinsic data StorageTarget<R, T> internal()

/// Existing mutable property. Getter/setter already exist in the source surface.
intrinsic data MutablePropertyTarget<R, T> internal(
  getter: GetterTarget<R, T>,
  setter: SetterTarget<R, T>,
  storage: Option<StorageTarget<R, T>>,
)

/// One compiler-issued declared data component.
intrinsic data DataComponentTarget<D, T> internal()

/// Existing declaration-only callable whose missing-body check was deferred by
/// provider preflight.
intrinsic data PendingCallableTarget<
  R,
  A: CompletePack<Type>,
  Out,
> internal()

intrinsic data PendingGetterTarget<R, T> internal()
```

These constructors are internal. Source cannot fabricate a target from a
selector string or descriptor.

### Target-view refinement

Every executable callable declaration has a general
`CallableTarget<R,A,Out>` view. When the declaration has a stronger known
shape, the compiler may additionally form a refinement view:

```text
GetterTarget<R,T>              → CallableTarget<R, Pack<>, T>
NullaryMethodTarget<R,Out>     → CallableTarget<R, Pack<>, Out>
UnaryMethodTarget<R,A,Out>     → corresponding one-slot CallableTarget
SetterTarget<R,T>              → corresponding setter CallableTarget
MutablePropertyTarget<R,T>     → coordinated getter + setter + storage target
```

The arrows are compiler target-view refinements, not user subtyping
declarations and not additional callable declarations.

For one attribute application/protocol phase, applicability considers all
legal views and chooses the unique most-specific applicable view. If two
applicable views are incomparable, the application is ambiguous and rejected.

This allows a generic cross-cutting attribute implemented for
`CallableTarget<R,A,Out>` to apply to a getter, while a getter-specific
attribute can consume `GetterTarget<R,T>` without re-deriving getter shape.

## 4. Elaboration diagnostics

All privileged contexts inherit deterministic declaration-diagnostic authority:

```telos
native primitive class AttributeContext is Object {
  /// Abort the current declaration transaction with an attribute diagnostic.
  native reject(_ message: String) -> Never
}
```

`reject` is compiler-elaboration authority, not an ordinary runtime error
mechanism.

## 5. Hidden layout slots

```telos
native primitive class LayoutSlot<R, T> is Object {
  native get(_ receiver: R) -> T
  native set(_ receiver: R, _ value: T) -> Unit

  native getOrInit(
    _ receiver: R,
    _ initializer: () -> T,
  ) -> T
}

/// Opaque handle to one attribute-owned slot for later dynamic mediation.
/// It has no receiver operations by itself.
native primitive class DynamicLayoutSlot<R, T> is Object {}
```

A slot has no selector, source field/component identity or observable offset.

## 6. Physical storage representation

```telos
native primitive class StorageCell<P> is Object {
  native load -> P
  native store(_ value: P) -> Unit
}

trait StorageRepresentation<T> {
  type Physical

  initialize(_ logical: T) -> Self::Physical
  read(_ cell: StorageCell<Self::Physical>) -> T
  write(_ cell: StorageCell<Self::Physical>, _ value: T) -> Unit
}

intrinsic data PhysicalStorage<R, T, Rep> internal()
  where Rep |= StorageRepresentation<T>
```

The logical source type remains `T`. `Physical` is representation only.

## 7. Layout derivation

```telos
native primitive class LayoutContext<R, Target> is AttributeContext {
  native reserve<T>(_ key: Symbol) -> LayoutSlot<R, T>

  native represent<T, Rep>(
    _ storage: StorageTarget<R, T>,
    using representation: Rep,
  ) -> PhysicalStorage<R, T, Rep>
    where Rep |= StorageRepresentation<T>

  native representComponent<T, Rep>(
    _ component: DataComponentTarget<R, T>,
    using representation: Rep,
  ) -> PhysicalStorage<R, T, Rep>
    where Rep |= StorageRepresentation<T>

}

trait LayoutDerive<R, Target> {
  deriveLayout(
    _ target: Target,
    _ context: LayoutContext<R, Target>,
  ) -> Unit
}
```

`LayoutContext` has no executable-body authority.

## 8. Existing implementation transformation

General method transforms preserve the declaration's exact Pack/result
contract without depending on one caller surface:

```telos
native primitive class ImplementationInvocation<
  R,
  A: CompletePack<Type>,
  Out,
> is Object {
  native receiver -> R
  native arguments -> A

  native proceed() -> Out
  native proceed(with arguments: A) -> Out
}

trait ImplementationTransform<
  R,
  A: CompletePack<Type>,
  Out,
> {
  invoke(
    _ invocation: ImplementationInvocation<R, A, Out>
  ) -> Out
}
```

Getter/setter transforms use shape-specific frames rather than forcing a
library to project a value out of an abstract Pack:

```telos
native primitive class GetterImplementationInvocation<R, T> is Object {
  native receiver -> R
  native proceed() -> T
}

trait GetterImplementationTransform<R, T> {
  invoke(_ invocation: GetterImplementationInvocation<R, T>) -> T
}

native primitive class SetterImplementationInvocation<R, T> is Object {
  native receiver -> R
  native value -> T

  native proceed() -> Unit
  native proceed(with value: T) -> Unit
}

trait SetterImplementationTransform<R, T> {
  invoke(_ invocation: SetterImplementationInvocation<R, T>) -> Unit
}
```

## 9. Pending-body provision

General callable provider:

```telos
native primitive class DerivedInvocation<
  R,
  A: CompletePack<Type>,
  Out,
> is Object {
  native receiver -> R
  native arguments -> A
}

trait ImplementationBody<
  R,
  A: CompletePack<Type>,
  Out,
> {
  invoke(_ invocation: DerivedInvocation<R, A, Out>) -> Out
}
```

Getter-specialized provider:

```telos
native primitive class DerivedGetterInvocation<R, T> is Object {
  native receiver -> R
}

trait GetterImplementationBody<R, T> {
  invoke(_ invocation: DerivedGetterInvocation<R, T>) -> T
}
```

There is no `proceed` because the source declaration had no previous body.

## 10. Implementation derivation

```telos
native primitive class ImplementationContext<R, Target> is AttributeContext {
  /// Retrieve a slot reserved by this same attribute application.
  native layout<T>(_ key: Symbol) -> LayoutSlot<R, T>

  native transform<A: CompletePack<Type>, Out, X>(
    _ callable: CallableTarget<R, A, Out>,
    using transformer: X,
  ) -> Unit
    where X |= ImplementationTransform<R, A, Out>

  native transformGetter<T, X>(
    _ getter: GetterTarget<R, T>,
    using transformer: X,
  ) -> Unit
    where X |= GetterImplementationTransform<R, T>

  native transformSetter<T, X>(
    _ setter: SetterTarget<R, T>,
    using transformer: X,
  ) -> Unit
    where X |= SetterImplementationTransform<R, T>

  native provide<A: CompletePack<Type>, Out, B>(
    _ target: PendingCallableTarget<R, A, Out>,
    using body: B,
  ) -> Unit
    where B |= ImplementationBody<R, A, Out>

  native provideGetter<T, B>(
    _ target: PendingGetterTarget<R, T>,
    using body: B,
  ) -> Unit
    where B |= GetterImplementationBody<R, T>

}

trait ImplementationDerive<R, Target> {
  deriveImplementation(
    _ target: Target,
    _ context: ImplementationContext<R, Target>,
  ) -> Unit
}
```

This split is load-bearing: `LayoutDerive` does not imply implementation
authority.

## 11. Declaration-owned runtime mediation

Proxy `Intercept<S>` is indexed by one promised surface S. A declaration
attribute is different: the same nominal method may be reached through many
legal caller surfaces. Declaration mediation is therefore surface-polymorphic
and gets its own narrow runtime capability.

The capability reuses the accepted **call evidence** of
`Invocation<S,Site,Arm>`, but not proxy continuation semantics. Proxy
`Invocation.proceed()` is a fresh live target send that may reselect an arm.
Declaration mediation has already selected the declaration/Arm and must instead
advance through one frozen wrapper chain.

```telos
/// Runtime capability for one declaration-mediation activation.
///
/// Site/Arm/selector/fixed-G facts come from accepted typed dispatch.
/// The hidden continuation cursor is declaration-specific.
native primitive class DeclarationInvocation<R, S, Site, Arm> is Object
  where Site |= CallSite<S>,
        Arm |= Intercepted<S>
{
  native arguments -> Arm::Arguments

  const selector -> Site::Sel { Site::Sel }

  const typeArguments
    -> PositionalPack<TypeDescriptor>
  { reifyTypes(Site::Generics) }

  /// Resume at the next declaration mediator, or at the effective
  /// implementation after the last mediator. Repeatable: each call starts
  /// from this invocation's same next-cursor.
  native proceed() -> Arm::Result

  native proceed(
    with arguments: Arm::Arguments
  ) -> Arm::Result

  /// Explicit redirect remains a fresh ordinary send.
  native forward(
    to target: S
  ) -> Arm::Result

  native forward(
    to target: S,
    with arguments: Arm::Arguments
  ) -> Arm::Result

  /// Receiver-relative access to an attribute-owned layout slot. These
  /// operations do not reveal the hidden target receiver.
  native layoutGet<T>(_ slot: DynamicLayoutSlot<R, T>) -> T

  native layoutSet<T>(
    _ slot: DynamicLayoutSlot<R, T>,
    _ value: T,
  ) -> Unit

  native layoutGetOrInit<T>(
    _ slot: DynamicLayoutSlot<R, T>,
    _ initializer: () -> T,
  ) -> T
}

/// Surface-polymorphic declaration interceptor.
///
/// S/Site/Arm are supplied by the runtime call. Implementations cannot assume
/// one installation-time surface or forge selected-arm evidence.
trait DeclarationIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
}
```

This is not a second dispatch system. Ordinary dispatch selects `Site`/`Arm`
once using the accepted route kernel. Declaration mediation then runs a frozen
cursor over that selected declaration's mediator chain. `proceed()` advances
that chain; `forward(to:)` is the separate operation that starts a fresh
ordinary send.

## 12. Dynamic behavior installation

```telos
native primitive class DynamicContext<R, Target> is AttributeContext {
  native layout<T>(_ key: Symbol) -> DynamicLayoutSlot<R, T>

  native intercept<I>(_ interceptor: I) -> Unit
    where I |= DeclarationIntercept<R>
}

trait DynamicBehavior<R, Target> {
  bind(
    _ target: Target,
    _ context: DynamicContext<R, Target>,
  ) -> Unit
}
```

A method-level attribute normally implements
`DynamicBehavior<R, CallableTarget<R,A,Out>>` (or a specialized getter/nullary
target).

Class-wide mediation is explicit:

```telos
native primitive class DynamicClassContext<R> is AttributeContext {
  native layout<T>(_ key: Symbol) -> DynamicLayoutSlot<R, T>

  native interceptAll<I>(_ interceptor: I) -> Unit
    where I |= DeclarationIntercept<R>
}

trait DynamicClassBehavior<R> {
  bindClass(
    _ target: ClassTarget<R>,
    _ context: DynamicClassContext<R>,
  ) -> Unit
}
```

`interceptAll` ranges only over the already-admitted interceptable
declarations of the published class behavior.

## 13. Registration

Registration accepts only compiler-created canonical registration targets.
This lets a framework constrain the callable shape without converting the
target back into a surface-specific arm key.

```telos
/// Compiler-derived only. User code cannot implement this trait.
intrinsic trait RegistrationTarget {}

intrinsic data Registration<K, Target, M> internal(
  key: K,
  target: Target,
  metadata: M,
)
  where Target |= RegistrationTarget

native primitive class RegistrationContext<Target> is AttributeContext {
  native publish<K, T, M>(
    _ key: K,
    _ target: T,
    metadata: M,
  ) -> Unit
    where T |= RegistrationTarget

}

trait RegistrationDerive<Target> {
  register(
    _ target: Target,
    _ context: RegistrationContext<Target>,
  ) -> Unit
}
```

The compiler derives `RegistrationTarget` for the canonical target forms that
are legal registration products, including general `CallableTarget`,
`GetterTarget`, `NullaryMethodTarget`, and `UnaryMethodTarget`.

A framework that accepts every method may implement its attribute for
`CallableTarget<R,A,Out>`. A test runner can restrict itself to
`NullaryMethodTarget<R,Unit>`. An event bus can require
`UnaryMethodTarget<R,E,Unit>`. The target itself retains the static shape
evidence; no Pack equality or runtime signature guessing is needed.

### Consuming published registrations

Frameworks query an initialized `Module` through
`attributeRegistrations<K, M>()`. The result is a positional Pack of
`PublishedRegistration<K, M>` values. A query includes entries whose key and
metadata satisfy both requested runtime types.

```telos
from universe.module import Module
from universe.attribute import PublishedRegistration
from universe.pack import PositionalPack

fn routes(_ provider: Module) -> PositionalPack<PublishedRegistration<String, Int>>
  = provider.attributeRegistrations<String, Int>()
```

Pass a module namespace as the argument to a framework function accepting
`Module`. The catalog is empty during that module's initializer. After
successful initialization it exposes every committed entry in publication
order, including duplicate keys. Frameworks choose key equality, organize
entries by key or target, and enforce their own duplicate policy.

Each target identifies the original declaration by its owner, selector,
dispatch side, and source arm number. Calling the target requires separate
invocation authority.

## 14. Capability matrix

| API | Hidden layout | Physical representation | Existing body | Pending body | Runtime mediation | Registration | New structural surface/conformance |
|---|---:|---:|---:|---:|---:|---:|---:|
| `Attribute` | no | no | no | no | no | no | no |
| `LayoutContext` | yes | yes | no | no | no | no | no |
| `ImplementationContext` | read own slots | no | yes | yes | no | no | no |
| `DynamicContext` | opaque own-slot handle | no | no | no | yes | no | no |
| `RegistrationContext` | no | no | no | no | no | yes | no |

No context exposes `defineMethod`, `addRoute`, `addField`,
`addComponent`, `addAssociatedType` or `addConformance`.

The privileged protocols deliberately do **not** use `|= Attribute` as a
supertrait edge. Attachment eligibility is the independent proof
`A |= Attribute`; privileged applicability additionally proves the relevant
protocol conformance on the same exact attribute type. This avoids manufacturing
several implied `Attribute` conformances when one attribute implements
multiple privileged protocols.

## 15. API invariants

| ID | Rule |
|---|---|
| ATTR-API-ATTRIBUTE-ORTHOGONAL | attachment requires `Attribute`; privileged protocol conformances are independent additional evidence |
| ATTR-API-NO-DEFINE | no attribute capability creates structural members or nominal conformance |
| ATTR-API-DECL-TARGET | installation targets are nominal declaration products, not viewer-surface arm evidence |
| ATTR-API-SHAPE | callable targets retain declared Pack/result shape where needed |
| ATTR-API-PENDING | body provision requires compiler-created pending-target evidence |
| ATTR-API-CAPABILITY-SPLIT | layout does not imply implementation/dynamic/registration authority |
| ATTR-API-OWN-SLOT | later phases can address only slots belonging to the same attribute application |
| ATTR-API-SURFACE-POLYMORPHIC | declaration runtime mediation is generic over caller surface S |
| ATTR-API-CALL-EVIDENCE-REUSE | DeclarationInvocation reuses accepted Site/Arm/selector/fixed-G evidence while owning declaration-specific continuation semantics |
| ATTR-API-RECEIVER-OPAQUE | dynamic mediation accesses host state without exposing hidden target receiver |
| ATTR-API-REGISTRATION | registration names existing declaration targets and does not alter dispatch |
