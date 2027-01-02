# Concurrent iteration

This chapter owns the iteration projections and bounded traversal operations
of `universe.concurrency`. [Iteration](../lang/traits/iteration.md) owns the
`Iter` and `Iterate` witnesses. [Universe iteration](iteration.md) owns the
lazy adapters and [cooperative concurrency](concurrency.md) owns execution,
task lifetimes, cancellation and transfer commitment.

## Choosing a source

| Source | When work runs | Who ends it |
|---|---|---|
| `source.iter.inspect(callback)` | After the upstream pull and before returning its item | The caller owns the upstream |
| `unfold(initial, transition)` | At each pull, before committing the successor state | The transition ends production with outer `None` |
| `generator.withItems(consume)` | One generator drive per requested item or terminal observation | The consumption scope closes unfinished production |
| `receiver.items()` | One potentially suspending receive per pull | The channel owner closes admission, readers drain accepted items |
| `mapConcurrent`, `mapUnordered` | On demand, up to a bounded window of admitted inputs | The operation cancels and joins remaining children |

A call to `next` may span many scheduler turns. A wait leaves the pull open.
Only the outer `None` denotes exhaustion. An item of type `Option<T>` can
therefore be `Some(None)` at the cursor boundary. Exhaustion is permanent,
including after a token is cancelled or a cursor's scope ends.

An observer may call `Fiber.yield(value)` in a directly driven fiber, use
the active producer's `YieldPort` in a generator, or charge its own executor
turn. The destination is explicit. Native frame and ownership restrictions
continue to apply. A failing observer has already consumed the upstream
item. A failing `unfold` transition leaves the previous state installed.
Neither operation rolls back external effects.

## Generator cursors

```telos
// Generator<Y, R>
withItems<A>(_ consume: (GeneratorIter<Y, R>) -> A) -> A
raised -> Option<Raised>

// YieldPort<Y, S>
yieldAll<I>(_ source: I) -> Unit
  where S == Unit, I |= Iterate, <I as Iterate>::Item == Y
```

A fresh generator grants a single consumer exclusive control for the dynamic
extent of `withItems`. The callback runs on the calling fiber. Only this fiber
may read its live cursor. Construction does not start the producer. Reentry
through `next()` or `close()` during consumption or cleanup returns
`Error(Consumed)`. A nested scope on the same generator or entering a
started, busy or finished generator raises `GeneratorIterationError::Refused`.
A factory must create a fresh generator for each independent run.

`GeneratorIter<Y, R>` implements `Iter` with `Item = Y` and inherits the
standard single-pass `Iterate` conformance. The final result belongs to
`generator.terminal`. The projection has no public constructor.

| Drive outcome | Effect of reading the cursor |
|---|---|
| `Yielded(y)` | Return `Some(y)` and leave the producer suspended |
| `Returned(r)`, `Closed` | Return sticky `None` |
| `Failed(cause)` | Propagate the producer failure, including on another read inside the scope |
| `Unrequested` | Raise `GeneratorIterationError::Unrequested` without inventing a value or spinning |
| Entry refusal | Raise `GeneratorIterationError::Refused(reason)` with the original `ResumeError` |

`Next.raised`, `Coroutine.raised` and `Generator.raised` retain the failed
drive's captured occurrence when present. Rethrowing preserves occurrence
identity. The private signal classified as `Closed` publishes no failure.
Yielding or returning an error object is successful data transfer.

A cursor that previously returned `None` stays exhausted. Reading a live
cursor from another fiber raises `WrongFiber`. On callback exit the scope
revokes live cursor access before cleanup. A later pull raises `Expired`.
These rules also apply to pulls through a retained lazy adapter.

### Early exit and cleanup

The scope calls close once on an unfinished producer on every callback exit,
including a raised failure. It never pulls an extra item to discover a final
result. Taking zero items leaves the body unentered. Taking exactly the
number of available yields can still close a producer suspended at its last
yield. Full traversal observes its final return through the extra pull for
exhaustion.

A terminal close or recovered return retains that terminal outcome. A new
cleanup failure propagates with normal `ensure` displacement. A suspended or
refused closure raises `GeneratorCleanupPending<Y, R>`. Its `generator` and
`outcome` fields retain the live owner and exact close result. The exclusive
reservation is released even on this path. The handler must service the
outstanding obligation, using `next()` after a suspension or retrying a
refused close when entry is available. No cleanup item is delivered to the
finished consumer. Dropping a handle does not run guest cleanup.

`yieldAll` checks the active port before acquiring the source cursor, even
for an empty source. It acquires once and waits for the consumer to resume
each yield before pulling again. Only a port with a `Unit` reply can delegate
in this way. The upstream remains under its owner's control. For nested
generators use `inner.withItems |items| { out.yieldAll(items) }`.

## Receiver and cooperative traversal

```telos
// Receiver<T>
items() -> PullIter<T>
items(cancelling token: CancellationToken) -> PullIter<T>

export fn checkpointed<I>(_ source: I, _ turn: Turn) -> InspectIter<I>
  where I |= Iter
export fn cancellable<I>(_ source: I, _ token: CancellationToken) -> CancellableIter<I>
  where I |= Iter
```

Receiver cursors compete for values. Open and empty means wait. Closed and
drained means exhaustion. A token participates in the receive itself,
including admission, withdrawal and the committed-transfer rule. An early
consumer exit leaves other receivers, the channel and the sender intact.
The pipeline owner must arrange closure or cancellation if the last reader
stops while a sender can block.

`checkpointed` charges the owning turn after each upstream item, including
items rejected by a later filter. `cancellable` observes an unmasked request
before each attempted upstream pull. Cancellation propagates through the
token's original condition. To withdraw a wait already in progress, pass
the token into that operation as well.

## Bounded concurrent transformations

```telos
export fn mapConcurrent<S, T, A>(
  _ source: S, limit: Int,
  transform: (<S as Iterate>::Item, CancellationToken) -> T,
  consume: (PullIter<T>) -> A
) -> A where S |= Iterate

export fn mapUnordered<S, T, A>(
  _ source: S, limit: Int,
  transform: (<S as Iterate>::Item, CancellationToken) -> T,
  consume: (PullIter<T>) -> A
) -> A where S |= Iterate

export fn forEachConcurrent<S>(
  _ source: S, limit: Int,
  action: (<S as Iterate>::Item, CancellationToken) -> Unit
) -> Unit where S |= Iterate
```

A positive limit bounds both simultaneous children and admitted inputs
whose result has yet to be consumed. Invalid limits raise `ArgumentError`
before starting the consumer or acquiring the input. Each worker receives
one item and its own linked cancellation token. The scope body alone
advances the source. Concurrent, recursive or expired use of its result
cursor raises an error.

The first demand acquires one input cursor and fills up to the limit or
exhaustion. A completed but unconsumed child still occupies one slot.
Only returning a result releases the slot. The next demand admits at most
one replacement. With no demand even the input factory stays untouched.
A source pull can wait while filling the window. A child failure requests
scope cancellation but cannot interrupt an independent wait inside that
pull. The source owner must arrange progress or cancellation for that wait.
Use a limit of one for a rendezvous protocol that requires consuming each
result before producing the next input.

The operation retains at most `limit` task handles for pending delivery,
including completed tasks held for input order. Working storage for the
window is O(`limit`), independent of the length of the source. This excludes
items, worker-local allocations and any collection built by the consumer.

`mapConcurrent` delivers in input order. `mapUnordered` delivers in task
completion order. Both return the consumer's value after the scope drains.
`forEachConcurrent` consumes all successful completions without retaining
a result list. None of these operations guarantees CPU parallelism.

A failed child cancels siblings. An early callback exit revokes the result
cursor and requests cancellation of unfinished work. All admitted children
are joined before exit, including their cleanup. Scope failure precedence
and occurrence identity follow [task scopes](concurrency.md#scopes).
Workers must cooperate at checkpoints or cancellable waits. A noncooperating
worker can delay return. The caller retains ownership of the input source.
