# Case study: a typed reactive attribute library

Status: **worked case for the candidate attribute specification**, 2026-11-19.

This case demonstrates why Telos needs richer attributes than passive metadata while retaining a fully static callable surface. The library provides `@signal`, `@computed`, and `@effect` without runtime method creation.

## 1. Desired user experience

```telos
class cart {
  @signal
  mut quantity: Int = 1

  @signal
  mut unitPrice: Money = Money.zero

  @computed
  subtotal -> Money = unitPrice * quantity

  @effect
  render() -> Void {
    ui.render(
      quantity: quantity,
      subtotal: subtotal,
    )
  }
}
```

The compiler-visible surface is exactly the declarations shown above. No subscription method, cache method, observer method, or hidden field appears in the public surface.

Runtime behavior is dynamic:

- a computed getter subscribes only to signals actually read during that execution;
- a signal write invalidates current dependents;
- an effect re-runs when its dynamically observed dependencies change;
- dependency sets may change from one execution to another.

This is dynamic-language-style reactivity with static method/property contracts.

## 2. Runtime substrate

The following runtime helpers are ordinary library/native implementation types. They are not attribute metaobjects.

```telos
native primitive class signalState is Object {
  init Self()
  native read() -> Void
  native changed() -> Void
}

native primitive class computedState<T> is Object {
  init Self()

  /// Tracks dependencies read by compute, caches T, and invalidates the
  /// cache when any dependency signals a change.
  native read(_ compute: () -> T) -> T
}

native primitive class effectState is Object {
  init Self()

  /// Runs body under dependency tracking and schedules it for re-execution
  /// when a dynamically observed dependency invalidates.
  native run<R>(_ body: () -> R) -> R
}
```

## 3. `@signal`

The attribute itself is ordinary data:

```telos
data signal()
impl Attribute for signal {}
```

### Getter transform

```telos
data signalRead<S, G>(
  state: LayoutSlot<S, signalState>,
) where G |= ArmOf<S>

impl<S, G, T> ImplementationTransform<S, G> for signalRead<S, G>
  where G |= ArmOf<S>,
        G::Arguments == Pack<>,
        G::Result == T
{
  invoke(_ invocation: ImplementationInvocation<S, G>) -> G::Result {
    let state = self.state.getOrInit(invocation.receiver) {
      signalState()
    }

    state.read()
    invocation.proceed()
  }
}
```

### Setter transform

```telos
data signalWrite<S, W>(
  state: LayoutSlot<S, signalState>,
) where W |= ArmOf<S>

impl<S, W, T> ImplementationTransform<S, W> for signalWrite<S, W>
  where W |= ArmOf<S>,
        W::Arguments == Pack<T>
{
  invoke(_ invocation: ImplementationInvocation<S, W>) -> W::Result {
    let state = self.state.getOrInit(invocation.receiver) {
      signalState()
    }

    let result = invocation.proceed()
    state.changed()
    result
  }
}
```

### Layout derivation

```telos
impl<S, G, W, T>
  LayoutDerive<S, MutablePropertyTarget<S, G, W, T>>
  for signal
  where G |= ArmOf<S>,
        W |= ArmOf<S>
{
  derive(
    _ target: MutablePropertyTarget<S, G, W, T>,
    _ context: LayoutContext<S, MutablePropertyTarget<S, G, W, T>>,
  ) -> LayoutPlan<MutablePropertyTarget<S, G, W, T>> {
    let state = context.reserve<signalState>(#state)

    context.transform(
      target.getter,
      using: signalRead<S, G>(state),
    )

    context.transform(
      target.setter,
      using: signalWrite<S, W>(state),
    )

    context.finish
  }
}
```

`@signal` is therefore legal only where the compiler can form a `MutablePropertyTarget`. It cannot be attached to an arbitrary method and cannot manufacture a setter for an immutable property.

## 4. `@computed`

`@computed` needs a typed per-receiver cache and wraps an existing getter.

```telos
data computed()
impl Attribute for computed {}

data computedRead<S, G, T>(
  state: LayoutSlot<S, computedState<T>>,
) where G |= ArmOf<S>

impl<S, G, T> ImplementationTransform<S, G> for computedRead<S, G, T>
  where G |= ArmOf<S>,
        G::Arguments == Pack<>,
        G::Result == T
{
  invoke(_ invocation: ImplementationInvocation<S, G>) -> G::Result {
    let state = self.state.getOrInit(invocation.receiver) {
      computedState<T>()
    }

    state.read {
      invocation.proceed()
    }
  }
}

impl<S, G, T> LayoutDerive<S, GetterTarget<S, G, T>> for computed
  where G |= ArmOf<S>
{
  derive(
    _ target: GetterTarget<S, G, T>,
    _ context: LayoutContext<S, GetterTarget<S, G, T>>,
  ) -> LayoutPlan<GetterTarget<S, G, T>> {
    let state = context.reserve<computedState<T>>(#state)

    context.transform(
      target.callable,
      using: computedRead<S, G, T>(state),
    )

    context.finish
  }
}
```

The result cache is `computedState<T>`, not `computedState<Any>`. The declared getter result therefore controls the entire reactive cache type.

## 5. `@effect`

An effect demonstrates a combined layout + dynamic attribute. It reserves receiver-local scheduling/dependency state, then binds runtime typed interception.

```telos
data effect()
impl Attribute for effect {}

impl<S, C> LayoutDerive<S, CallableTarget<S, C>> for effect
  where C |= ArmOf<S>
{
  derive(
    _ target: CallableTarget<S, C>,
    _ context: LayoutContext<S, CallableTarget<S, C>>,
  ) -> LayoutPlan<CallableTarget<S, C>> {
    context.reserve<effectState>(#state)
    context.finish
  }
}
```

The interceptor receives a receiver-bound state capability, not the hidden target receiver:

```telos
data effectIntercept(
  state: BoundLayoutSlot<effectState>,
)

impl<S> Intercept<S> for effectIntercept {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let state = self.state.getOrInit { effectState() }

    state.run {
      invocation.proceed()
    }
  }
}

impl<S, C> DynamicBehavior<S, C> for effect
  where C |= ArmOf<S>
{
  bind(
    _ target: CallableTarget<S, C>,
    _ context: DynamicContext<S, C>,
  ) -> DynamicPlan<S, C> {
    context.intercept(
      effectIntercept(context.boundLayout<effectState>(#state))
    )
  }
}
```

## 6. What the type system proves

For the example `subtotal -> Money`, the compiler knows before attribute execution:

```text
getter arm C
C::Arguments == Pack<>
C::Result    == Money
```

`computedRead` can therefore only return `Money`. It cannot cache or produce a `String` without an ordinary type error.

For `quantity: Int`, `@signal` receives both the exact getter and setter targets. The setter transform receives a pack containing an `Int`; no `Dynamic` message decoding occurs.

## 7. What remains dynamic

At runtime the graph might evolve:

```text
render
  reads subtotal
    reads quantity + unitPrice

quantity changes
  → subtotal invalidated
  → render scheduled

next render branch may read a different signal set
```

That variability is not a type-system problem. Every edge in the graph refers to runtime dependency state, while every property/method invocation still obeys its statically known callable contract.

## 8. Why hidden slots are necessary

A global map from receiver identity to reactive state would retain receivers or require a complicated weak/ephemeron side table. The layout slot makes state receiver-owned and GC-correct while remaining absent from the language-visible fields/components.

Data values are not valid hosts for this stateful reactive model because they have no mutable identity-bearing receiver storage. `@signal`, `@computed`, and `@effect` therefore target identity-bearing class behavior.

## 9. Composition example

```telos
class cart {
  @signal
  mut quantity: Int = 1

  @computed
  @timed
  subtotal -> Money = unitPrice * quantity
}
```

`@computed` is a layout/implementation transform; `@timed` is dynamic behavior. The computed implementation is fixed first, and the runtime timing interceptor surrounds calls according to source-order composition.

## 10. Case conclusions

This case justifies all of the following capabilities without arbitrary method installation:

- typed hidden receiver state;
- exact getter/setter implementation transformation;
- generic result-indexed caches;
- pre-publication binding of runtime interception;
- receiver-bound dynamic state without proxy unwrapping;
- ordinary attribute composition.
