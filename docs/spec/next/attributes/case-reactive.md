# Case study: a typed reactive attribute library

Status: **worked case for the candidate attribute specification**, revised 2026-11-19.

This case demonstrates dynamic dependency tracking behind a fully static
declaration surface.

## 1. User experience

```telos
class cart {
  @signal
  mut quantity: Int = 1

  @signal
  mut unitPrice: Money = Money.zero

  @computed
  subtotal -> Money = unitPrice * quantity

  @effect
  render() -> Unit {
    ui.render(quantity: quantity, subtotal: subtotal)
  }
}
```

The compiler-visible surface is exactly the declarations above. No observer
method, subscription method, hidden field, or dynamically installed property is
added.

The runtime dependency graph remains dynamic.

## 2. Runtime substrate

These helpers are ordinary runtime implementation types, not compiler
metaobjects:

```telos
native primitive class SignalState is Object {
  init Self()

  native read() -> Unit
  native changed() -> Unit
}

native primitive class ComputedState<T> is Object {
  init Self()

  /// Tracks dependencies read by compute and caches T until invalidated.
  native read(_ compute: () -> T) -> T
}

native primitive class EffectState is Object {
  init Self()

  /// Runs operation under dependency tracking and schedules reruns after
  /// invalidation.
  native run<R>(_ operation: () -> R) -> R
}
```

## 3. `@signal`

```telos
data signal()
impl Attribute for signal {}
```

A signal is legal only for an existing mutable property on a receiver whose
target admits hidden state.

### Layout

```telos
impl<R, T>
  LayoutDerive<R, MutablePropertyTarget<R, T>>
  for signal
  where MutablePropertyTarget<R, T> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: MutablePropertyTarget<R, T>,
    _ context: LayoutContext<R, MutablePropertyTarget<R, T>>,
  ) -> LayoutPlan<MutablePropertyTarget<R, T>> {
    context.reserve<SignalState>(#state)
    context.finish
  }
}
```

### Getter transform

```telos
data signalRead<R>(
  _ state: LayoutSlot<R, SignalState>,
)

impl<R, T> GetterImplementationTransform<R, T> for signalRead<R> {
  invoke(
    _ invocation: GetterImplementationInvocation<R, T>
  ) -> T {
    let state = self.state.getOrInit(
      invocation.receiver,
      || { SignalState() },
    )

    state.read()
    invocation.proceed()
  }
}
```

### Setter transform

```telos
data signalWrite<R>(
  _ state: LayoutSlot<R, SignalState>,
)

impl<R, T> SetterImplementationTransform<R, T> for signalWrite<R> {
  invoke(
    _ invocation: SetterImplementationInvocation<R, T>
  ) -> Unit {
    let state = self.state.getOrInit(
      invocation.receiver,
      || { SignalState() },
    )

    invocation.proceed()
    state.changed()
  }
}
```

The conservative form invalidates after every successful setter activation.
A future variant may suppress invalidation when the logical value is unchanged,
but only under an explicit law/evidence requirement such as `T |= Eq`.

### Implementation plan

```telos
impl<R, T>
  ImplementationDerive<R, MutablePropertyTarget<R, T>>
  for signal
{
  deriveImplementation(
    _ target: MutablePropertyTarget<R, T>,
    _ context: ImplementationContext<R, MutablePropertyTarget<R, T>>,
  ) -> ImplementationPlan<MutablePropertyTarget<R, T>> {
    let state = context.layout<SignalState>(#state)

    context.transformGetter(
      target.getter,
      using: signalRead<R>(state),
    )

    context.transformSetter(
      target.setter,
      using: signalWrite<R>(state),
    )

    context.finish
  }
}
```

`@signal` therefore cannot manufacture a setter. The source declaration must
already be mutable.

## 4. `@computed`

`@computed` wraps an existing getter and owns a result-typed receiver cache.

```telos
data computed()
impl Attribute for computed {}

impl<R, T>
  LayoutDerive<R, GetterTarget<R, T>>
  for computed
  where GetterTarget<R, T> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: GetterTarget<R, T>,
    _ context: LayoutContext<R, GetterTarget<R, T>>,
  ) -> LayoutPlan<GetterTarget<R, T>> {
    context.reserve<ComputedState<T>>(#state)
    context.finish
  }
}

data computedRead<R, T>(
  _ state: LayoutSlot<R, ComputedState<T>>,
)

impl<R, T>
  GetterImplementationTransform<R, T>
  for computedRead<R, T>
{
  invoke(
    _ invocation: GetterImplementationInvocation<R, T>
  ) -> T {
    let state = self.state.getOrInit(
      invocation.receiver,
      || { ComputedState<T>() },
    )

    state.read(|| { invocation.proceed() })
  }
}

impl<R, T>
  ImplementationDerive<R, GetterTarget<R, T>>
  for computed
{
  deriveImplementation(
    _ target: GetterTarget<R, T>,
    _ context: ImplementationContext<R, GetterTarget<R, T>>,
  ) -> ImplementationPlan<GetterTarget<R, T>> {
    context.transformGetter(
      target,
      using: computedRead<R, T>(
        context.layout<ComputedState<T>>(#state)
      ),
    )

    context.finish
  }
}
```

For `subtotal -> Money`, the hidden state is
`ComputedState<Money>`; there is no `Any` cache or reflective return cast.

## 5. `@effect`

An effect is intentionally narrower than an arbitrary dynamic method policy:
this library defines it only for an existing nullary `Unit` method.

```telos
data effect()
impl Attribute for effect {}

impl<R>
  LayoutDerive<R, NullaryMethodTarget<R, Unit>>
  for effect
  where NullaryMethodTarget<R, Unit> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: NullaryMethodTarget<R, Unit>,
    _ context: LayoutContext<R, NullaryMethodTarget<R, Unit>>,
  ) -> LayoutPlan<NullaryMethodTarget<R, Unit>> {
    context.reserve<EffectState>(#state)
    context.finish
  }
}
```

The runtime handler is surface-polymorphic. It does not freeze one caller
surface when the declaration is published.

```telos
data effectIntercept<R>(
  _ state: DynamicLayoutSlot<R, EffectState>,
)

impl<R> DeclarationIntercept<R> for effectIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let state = invocation.layoutGetOrInit(
      self.state,
      || { EffectState() },
    )

    state.run(|| {
      invocation.underlying.proceed()
    })
  }
}

impl<R>
  DynamicBehavior<R, NullaryMethodTarget<R, Unit>>
  for effect
{
  bind(
    _ target: NullaryMethodTarget<R, Unit>,
    _ context: DynamicContext<R, NullaryMethodTarget<R, Unit>>,
  ) -> DynamicPlan<R, NullaryMethodTarget<R, Unit>> {
    context.intercept(
      effectIntercept<R>(context.layout<EffectState>(#state))
    )
  }
}
```

`DeclarationInvocation` supplies receiver-relative state authority without
exposing the receiver, while `invocation.underlying` retains accepted
`Invocation<S,Site,Arm>` proceed semantics.

## 6. Static proof versus dynamic graph

For the user example the compiler proves:

```text
quantity getter          -> Int
quantity setter          Int -> Unit
unitPrice getter         -> Money
unitPrice setter         Money -> Unit
subtotal getter          -> Money
render method            () -> Unit
all derived implementations preserve those declarations
```

Runtime execution may discover:

```text
render
  → subtotal
      → quantity
      → unitPrice

quantity changes
  → subtotal invalidated
  → render scheduled
```

A later run may observe a different dependency set. Dynamic dependency edges do
not imply dynamic callable shape.

## 7. Why hidden layout state matters

A strong global `Map<receiver,state>` would retain receivers. A weak global
table would move GC/lifetime correctness into a side structure.

Attribute-owned layout makes state receiver-owned and statically typed while
remaining absent from source field/property reflection.

Because this state relies on receiver identity and mutation, the library
targets identity-bearing classes rather than allocation-identity-free data.

## 8. Composition

```telos
class cart {
  @computed
  @timed
  subtotal -> Money = unitPrice * quantity
}
```

`@computed` changes the existing getter implementation.
`@timed` installs runtime declaration mediation.

Both preserve `() -> Money`, but they occupy different executable tiers:

```text
timed declaration mediation
  ↓
computed getter transform/cache
  ↓
source getter body
```

Reversing these two source attributes does not move the computed transform
outside timing mediation; phase precedence is fixed. Source order affects
execution order only between multiple attributes in the same implementation or
dynamic tier.

## 9. Case result

This library justifies:

- typed hidden receiver state;
- exact property implementation transformation;
- generic result-indexed caches;
- frozen but runtime-dynamic mediation;
- surface-polymorphic intercepted calls;
- dynamic dependency tracking behind a fixed type-system-visible API.
