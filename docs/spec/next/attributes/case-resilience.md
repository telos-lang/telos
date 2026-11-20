# Case study: resilience, synchronization, tracing, and transactions

Status: **worked case for the candidate attribute specification**, revised 2026-11-20.

This case demonstrates runtime-heavy policies whose topology is frozen before
publication while their decisions remain dynamic.

Current Telos has no source-level typed `raises E` clause. Libraries that
want typed failure values may expose `Result<T,E>`.

## 1. Usage

```telos
class remoteStore {
  @timed
  @retry(every: 13s, maximum: 5)
  @circuitBreaker(failures: 5, resetAfter: 30s)
  fetch(_ id: Id) -> Item {
    transport.fetch(id)
  }

  @synchronized
  @transaction
  save(_ item: Item) -> Unit {
    database.save(item)
  }
}
```

No method is installed by these attributes. They mediate declarations that
already exist.

## 2. Timing

```telos
native primitive class AttributeClock is Object {
  native Self.nowTicks -> Int
}

native primitive class AttributeMetrics is Object {
  native Self.observe(_ selector: Selector, _ elapsedTicks: Int) -> Unit
}

data timed()
impl Attribute for timed {}

impl<R> DeclarationIntercept<R> for timed {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let started = AttributeClock.nowTicks
    let result = invocation.proceed()

    AttributeMetrics.observe(
      invocation.selector,
      AttributeClock.nowTicks - started,
    )

    result
  }
}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for timed
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.intercept(self)
  }
}
```

The same nominal method can be called through different valid surfaces; the
handler receives the actual runtime `S, Site, Arm` each time.

## 3. Retry

Repeatable declaration `proceed` is the core primitive. Its cursor is stable: every retry resumes at the same next inner mediator/effective implementation rather than starting a fresh target send or re-entering the `retry` mediator.

```telos
native primitive class RetryRuntime is Object {
  native Self.run<R>(
    every: Duration,
    maximum: Int,
    operation: () -> R,
  ) -> R
}

data retry(every: Duration, maximum: Int)
impl Attribute for retry {}

impl<R> DeclarationIntercept<R> for retry {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    RetryRuntime.run(
      every: self.every,
      maximum: self.maximum,
      operation: || { invocation.proceed() },
    )
  }
}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for retry
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    if self.every <= 0s {
      context.reject("retry interval must be positive")
    }

    if self.maximum < 1 {
      context.reject("retry maximum must be positive")
    }

    context.intercept(self)
  }
}
```

`RetryRuntime` may use ordinary runtime error handling to decide when to
repeat. Every successful handler completion remains `Arm::Result`.

## 4. Synchronization

Synchronization combines nominal receiver layout with surface-polymorphic
runtime mediation.

```telos
native primitive class Lock is Object {
  init Self()

  native with<R>(_ operation: () -> R) -> R
}

data synchronized()
impl Attribute for synchronized {}

impl<R, A: CompletePack<Type>, Out>
  LayoutDerive<R, CallableTarget<R, A, Out>>
  for synchronized
  where CallableTarget<R, A, Out> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: CallableTarget<R, A, Out>,
    _ context: LayoutContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.reserve<Lock>(#lock)
  }
}

data synchronizedIntercept<R>(
  _ mutex: DynamicLayoutSlot<R, Lock>,
)

impl<R> DeclarationIntercept<R> for synchronizedIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let mutex = invocation.layoutGetOrInit(
      self.mutex,
      || { Lock() },
    )

    mutex.with(|| { invocation.proceed() })
  }
}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for synchronized
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.intercept(
      synchronizedIntercept<R>(context.layout<Lock>(#lock))
    )
  }
}
```

No receiver-keyed global map or public target-receiver accessor is required.

## 5. Circuit breaker

```telos
native primitive class BreakerState is Object {
  init Self(_ failures: Int, _ resetAfter: Duration)

  native run<R>(_ operation: () -> R) -> R
}

data circuitBreaker(
  failures: Int,
  resetAfter: Duration,
)
impl Attribute for circuitBreaker {}

impl<R, A: CompletePack<Type>, Out>
  LayoutDerive<R, CallableTarget<R, A, Out>>
  for circuitBreaker
  where CallableTarget<R, A, Out> |= StatefulLayoutTarget<R>
{
  deriveLayout(
    _ target: CallableTarget<R, A, Out>,
    _ context: LayoutContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    if self.failures < 1 {
      context.reject("circuitBreaker failures must be positive")
    }

    context.reserve<BreakerState>(#state)
  }
}

data breakerIntercept<R>(
  _ failures: Int,
  _ resetAfter: Duration,
  _ state: DynamicLayoutSlot<R, BreakerState>,
)

impl<R> DeclarationIntercept<R> for breakerIntercept<R> {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let state = invocation.layoutGetOrInit(
      self.state,
      || { BreakerState(self.failures, self.resetAfter) },
    )

    state.run(|| { invocation.proceed() })
  }
}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for circuitBreaker
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.intercept(
      breakerIntercept<R>(
        self.failures,
        self.resetAfter,
        context.layout<BreakerState>(#state),
      )
    )
  }
}
```

The breaker can transition among closed/open/half-open states at runtime without
changing method existence or contract.

## 6. Transactions

```telos
native primitive class TransactionRuntime is Object {
  native Self.run<R>(_ operation: () -> R) -> R
}

data transaction()
impl Attribute for transaction {}

impl<R> DeclarationIntercept<R> for transaction {
  intercept<S, Site, Arm>(
    around invocation: DeclarationInvocation<R, S, Site, Arm>
  ) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    TransactionRuntime.run(|| { invocation.proceed() })
  }
}

impl<R, A: CompletePack<Type>, Out>
  DynamicBehavior<R, CallableTarget<R, A, Out>>
  for transaction
{
  bind(
    _ target: CallableTarget<R, A, Out>,
    _ context: DynamicContext<R, CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.intercept(self)
  }
}
```

Transaction commit/rollback follows ordinary runtime success/error control flow.
No new effect type is introduced.

## 7. Composition

```telos
@timed
@retry(every: 13s, maximum: 5)
@circuitBreaker(failures: 5, resetAfter: 30s)
fetch(_ id: Id) -> Item { ... }
```

has the declared wrapper order:

```text
timed(
  retry(
    circuitBreaker(
      original
    )
  )
)
```

Moving `@timed` below `@retry` changes whether one whole retry sequence or
each attempt is measured. With `@timed` outside `@retry`, retry's repeated
`proceed()` calls begin below retry and therefore do not re-enter timed. With
`@timed` inside `@retry`, each retry attempt enters timed from retry's
next-cursor.

## 8. What remains fixed

Runtime policy can observe and mutate its own state, but cannot change:

- declaration/selector existence;
- route declaration identity;
- parameter/result contract;
- generic binder shape;
- visibility/finality;
- installed wrapper order;
- which nominal declaration the attribute belongs to.

The caller surface `S` is *not* frozen. It is supplied by each runtime call,
which is exactly why declaration mediation remains compatible with structural
protocol views.

## 9. Case result

This family justifies:

- repeatable proceed;
- nominal receiver-owned state;
- runtime state machines;
- source-ordered mediation;
- surface-polymorphic call interception;
- frozen installation with dynamic policy.
