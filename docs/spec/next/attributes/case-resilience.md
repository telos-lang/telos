# Case study: resilience, synchronization, tracing, and transactions

Status: **worked case for the candidate attribute specification**, 2026-11-19.

This case demonstrates runtime-heavy attributes whose installation is frozen but whose decisions are intentionally dynamic.

## 1. Usage

```telos
class remoteStore {
  @timed
  @retry(maximum: 3)
  @circuitBreaker(failures: 5, resetAfter: 30.seconds)
  fetch(_ id: Id) -> Item raises NetworkError {
    transport.fetch(id)
  }

  @synchronized
  @transaction
  save(_ item: Item) -> Void raises PersistenceError {
    database.save(item)
  }
}
```

The methods and their error/result contracts are ordinary declarations. Attributes add operational policy only.

## 2. Timing

```telos
data timed()
impl Attribute for timed {}

impl<S> Intercept<S> for timed {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let started = Clock.monotonic.now
    let result = invocation.proceed()
    Metrics.observe(invocation.selector, Clock.monotonic.now - started)
    result
  }
}

impl<S, C> DynamicBehavior<S, C> for timed
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(self)
  }
}
```

The telemetry operation must itself obey the target's effect contract or be defined as non-raising/contained by the metrics library.

## 3. Retry

Retry uses repeated `proceed`, which is explicitly legal in the accepted interception model.

```telos
native class retryRuntime {
  native Self.run<R>(
    maximum: Int,
    _ operation: () -> R,
  ) -> R
}

data retry(maximum: Int)
impl Attribute for retry {}

impl<S> Intercept<S> for retry {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    retryRuntime.run(maximum: self.maximum) {
      invocation.proceed()
    }
  }
}

impl<S, C> DynamicBehavior<S, C> for retry
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(self)
  }
}
```

A production `retryRuntime` must define which declared failures are retryable. It cannot introduce a new error outside `Arm::Result`/the target's raises contract.

## 4. Synchronization

Synchronization needs one lock per receiver, not one lock per decorator object and not a global receiver map.

```telos
native primitive class lock is Object {
  init Self()
  native with<R>(_ body: () -> R) -> R
}

data synchronized()
impl Attribute for synchronized {}

impl<S, C> LayoutDerive<S, CallableTarget<S, C>> for synchronized
  where C |= ArmOf<S>
{
  derive(_ target: CallableTarget<S, C>, _ context: LayoutContext<S, CallableTarget<S, C>>)
    -> LayoutPlan<CallableTarget<S, C>>
  {
    context.reserve<lock>(#lock)
    context.finish
  }
}

data synchronizedIntercept(
  mutex: BoundLayoutSlot<lock>,
)

impl<S> Intercept<S> for synchronizedIntercept {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let mutex = self.mutex.getOrInit { lock() }
    mutex.with { invocation.proceed() }
  }
}

impl<S, C> DynamicBehavior<S, C> for synchronized
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(
      synchronizedIntercept(context.boundLayout<lock>(#lock))
    )
  }
}
```

This attribute is invalid on non-stateful data targets because its semantics require identity-bearing receiver state.

## 5. Circuit breaker

```telos
native primitive class breakerState is Object {
  init Self(failures: Int, resetAfter: Duration)
  native run<R>(_ operation: () -> R) -> R
}

data circuitBreaker(
  failures: Int,
  resetAfter: Duration,
)
impl Attribute for circuitBreaker {}

impl<S, C> LayoutDerive<S, CallableTarget<S, C>> for circuitBreaker
  where C |= ArmOf<S>
{
  derive(_ target: CallableTarget<S, C>, _ context: LayoutContext<S, CallableTarget<S, C>>)
    -> LayoutPlan<CallableTarget<S, C>>
  {
    context.reserve<breakerState>(#state)
    context.finish
  }
}

data breakerIntercept(
  failures: Int,
  resetAfter: Duration,
  state: BoundLayoutSlot<breakerState>,
)

impl<S> Intercept<S> for breakerIntercept {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let state = self.state.getOrInit {
      breakerState(
        failures: self.failures,
        resetAfter: self.resetAfter,
      )
    }

    state.run { invocation.proceed() }
  }
}

impl<S, C> DynamicBehavior<S, C> for circuitBreaker
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(
      breakerIntercept(
        failures: self.failures,
        resetAfter: self.resetAfter,
        state: context.boundLayout<breakerState>(#state),
      )
    )
  }
}
```

## 6. Transactions

```telos
native class transactionRuntime {
  native Self.run<R>(_ operation: () -> R) -> R
}

data transaction()
impl Attribute for transaction {}

impl<S> Intercept<S> for transaction {
  intercept<Site, Arm>(
    around invocation: Invocation<S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    transactionRuntime.run { invocation.proceed() }
  }
}

impl<S, C> DynamicBehavior<S, C> for transaction
  where C |= ArmOf<S>
{
  bind(_ target: CallableTarget<S, C>, _ context: DynamicContext<S, C>)
    -> DynamicPlan<S, C>
  {
    context.intercept(self)
  }
}
```

The transaction helper is responsible for commit/rollback on ordinary success/failure paths. It cannot widen the method's declared error contract.

## 7. Composition semantics

For:

```telos
@timed
@retry(maximum: 3)
@circuitBreaker(failures: 5, resetAfter: 30.seconds)
fetch(_ id: Id) -> Item { ... }
```

the wrapper structure is:

```text
timed(
  retry(
    circuitBreaker(
      original
    )
  )
)
```

Timing therefore measures the whole retry operation. Moving `@timed` below `@retry` measures each retry activation separately.

## 8. Runtime policy remains dynamic

The circuit breaker can transition among closed/open/half-open states at runtime; the retry policy can respond to actual failures; the transaction can respond to actual control flow. None of those state transitions changes:

- whether `fetch` exists;
- its selector;
- its argument pack;
- its result/error contract;
- its generic shape;
- its visibility;
- the installed wrapper topology.

That is the exact boundary this attribute model is designed to preserve.

## 9. Case conclusions

These examples justify:

- zero-or-more proceed semantics;
- receiver-owned hidden state;
- dynamic state machines;
- effect/raise validation at plan admission;
- source-ordered interceptor composition;
- frozen installation with dynamic runtime policy.
