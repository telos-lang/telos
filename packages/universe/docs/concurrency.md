# `universe.concurrency`

Use a generator when a caller decides when the producer should advance.
Use a channel when independently scheduled tasks exchange values.
Use a task scope to keep workers and their cancellation under one owner.
All three support lazy pipelines through `universe.iteration`.

For a single reply, `Future<T>` represents the pending result.
`CompletionSource<T>` lets a producer keep settlement authority while
sharing its observation with readers. A `FutureSubscription` represents
an interest that a reader can withdraw. `Backoff` computes delays for
retry loops. Import these types from `universe.concurrency`. The root
provides `System` for scheduler operations.

## Choose where a yield goes

An ordinary iterator can report progress with `inspect`. Calling
`Fiber.yield(n)` inside that callback sends `n` to the fiber's driver.
When the driver resumes, the cursor delivers the original item. In a
generator body, call `out.yield(n)` to send the event to the generator's
consumer. For example, a computation can report `10, 20, 30` while
passing the digits `1, 2, 3` into a function that returns `123`.

## Consume an imperative producer

```telos
from universe.concurrency import Generator, CoroutineStop
from universe.iteration import Iter, Iterate

let source = Generator<Int, String>(|out| {
  out.yield(1)
  out.yieldAll([2, 3, 4])
  "done"
})

let squares = source.withItems |items| {
  items.filter(|n| { n % 2 == 0 }).map(|n| { n * n }).toList
}
print(squares.toString)
match source.terminal.unwrap {
  CoroutineStop::Returned(summary) => print(summary)
  _ => throw Error("Expected a completed traversal")
}
```

This prints `[4, 16]` and `done`. Make a fresh generator for each run.
Consume lazy adapters inside the callback. A short circuit such as
`take(1)` closes unfinished production on exit. Even when you take exactly
four elements, the producer can still be suspended at its last yield.
Full traversal requests the final stop.

A generator can wait during cleanup. If cleanup deliberately yields or
suspends again, handle `GeneratorCleanupPending<Y, R>`. Its `outcome` holds
the close result and its `generator` is still live. Resume after a suspension
with `next()`. If entry was refused, address the refusal before retrying
closure. Use the explicit `next()` and `close()` driver for protocols that
exchange cleanup messages.

See [progress reporting, recursive traversal and nested delegation](../../../examples/generator_iteration.telos).

## Bound concurrent work

```telos
import universe.concurrency as concurrent
from universe.iteration import Iter, Iterate

let doubled = concurrent.mapConcurrent([1, 2, 3], limit: 2,
  transform: |n, stop| { stop.checkpoint(); n * 2 },
  consume: |items| { items.toList })
print(doubled.toString)
```

Here the input literal gives `n` the type `Int`. The transform also
returns an `Int`, so `items` is a `PullIter<Int>` and `doubled` is a
`List<Int>`. The example prints `[2, 4, 6]`.

`mapConcurrent` delivers in source order. `mapUnordered` delivers in
completion order. `forEachConcurrent(source, limit: n, action: work)`
runs an action and waits for completion. All three bound admitted work,
including results waiting for their turn. The first pull fills the window.
Use a limit of one when the source waits for each result before releasing
the next input. Pass worker tokens into cancellable waits so early exit
can finish joining workers. A worker failure cannot interrupt an unrelated
wait in the source. Arrange a way to release that wait when using a live
input such as a channel.

A receiver's `items(cancelling: token)` waits for messages and drains
accepted values after closure. Stopping the cursor leaves the channel open.
If a sender could block after the last reader exits, its owner must cancel
it or close the channel. See the [bounded invoice example](../../../examples/concurrent_iteration.telos).

## Observe and schedule traversal

`concurrent.checkpointed(input.iter, turn)` charges the job's budget per
item. Place it before a filter to charge rejected candidates too.
`concurrent.cancellable(input.iter, token)` checks the token before asking
for another element. Pass it to a pending operation as well if the wait
itself needs to be interruptible.

See the [execution and task contracts](../../../docs/spec/universe/concurrency.md)
and [concurrent iteration](../../../docs/spec/universe/concurrent-iteration.md).
