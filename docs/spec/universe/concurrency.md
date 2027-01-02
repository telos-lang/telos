# Universe cooperative concurrency

**Scope.** This chapter owns the public contracts of `universe.concurrency`
and its interaction with the scheduling operations of `universe.system::System`.
The [Universe package](README.md) owns module identity and prelude policy.
[Guest raises](../lang/diagnostic/error-model.md) and
[Result](../lang/diagnostic/result.md) govern failure transport and ordinary
result values respectively.

**Implementation status.** The contracts below describe the current source
surface, including work in progress. The source and fixture references at
the end identify evidence for review. Runtime conformance remains unverified.

- [Modules and authority](#1-modules-and-authority)
- [Fibers and explicit transfers](#2-fibers-and-explicit-transfers)
- [Futures and notifications](#3-futures-and-notifications)
- [Failure occurrences](#4-failure-occurrences)
- [Cancellation, tasks and service ownership](#5-cancellation-tasks-and-service-ownership)
- [Scheduling and shutdown](#6-scheduling-and-shutdown)
- [Communication and distribution](#7-communication-and-distribution)
- [Synchronization](#8-synchronization)
- [Conformance references](#9-conformance-references)

## 1. Modules and authority

Import public types from [`universe.concurrency`](../../../packages/universe/src/concurrency/.telos).
The facade exposes the `fiber` submodule. Re-exporting a declaration preserves
its defining identity. The [Universe root](../../../packages/universe/src/.telos)
also re-exports `Backoff`, `CompletionSource`, `Fiber`, `Future` and `FutureSubscription` from this facade
and `System` directly from [`universe.system`](../../../packages/universe/src/system.telos).

| Declaring module under `universe.concurrency` | Facade exports |
|---|---|
| [`fiber`](../../../packages/universe/src/concurrency/fiber.telos) | `Fiber` |
| [`execution`](../../../packages/universe/src/concurrency/execution.telos) | `Execution`, `ExecutionStop`, `Continuation`, `ResumeError` |
| [`future`](../../../packages/universe/src/concurrency/future.telos) | `Future`, `FutureView` |
| [`subscription`](../../../packages/universe/src/concurrency/subscription.telos) | `FutureSubscription` |
| [`completion_source`](../../../packages/universe/src/concurrency/completion_source.telos) | `CompletionSource` |
| [`backoff`](../../../packages/universe/src/concurrency/backoff.telos) | `Backoff` |
| [`channel`](../../../packages/universe/src/concurrency/channel.telos) | `Channel`, `ChannelSelector`, `Sender`, `Receiver`, `SendResult`, `ReceiveResult`, `TrySendResult`, `TryReceiveResult` |
| [`cancellation`](../../../packages/universe/src/concurrency/cancellation.telos) | `CancellationReason`, `CancellationToken`, `CancellationSource` |
| [`task`](../../../packages/universe/src/concurrency/task.telos) | `Task`, `TaskId`, `TaskScopeId`, `TaskOutcome`, `TaskState`, `TaskSnapshot` |
| [`task_scope`](../../../packages/universe/src/concurrency/task_scope.telos) | `TaskScope`, `TaskScopeSnapshot` |
| [`supervisor`](../../../packages/universe/src/concurrency/supervisor.telos) | `ServiceSupervisor`, `ServiceFailure` |
| [`computation`](../../../packages/universe/src/concurrency/computation.telos) | `Next`, `Port`, `Reply`, `Step` |
| [`semaphore`](../../../packages/universe/src/concurrency/semaphore.telos) | `Semaphore`, `PermitResult` |
| [`mutex`](../../../packages/universe/src/concurrency/mutex.telos) | `Mutex`, `LockResult` |
| [`barrier`](../../../packages/universe/src/concurrency/barrier.telos) | `Barrier`, `BarrierParticipant`, `BarrierResult` |
| [`distribution`](../../../packages/universe/src/concurrency/distribution.telos) | `Broadcast`, `BroadcastSubscription`, `Latest`, `LatestSubscription`, `Versioned` |
| [`generator`](../../../packages/universe/src/concurrency/generator.telos) | `Coroutine`, `CoroutineStop`, `Generator`, `YieldPort` |
| [`generator_iter`](../../../packages/universe/src/concurrency/generator_iter.telos) | `GeneratorIter`, `GeneratorIterationError`, `GeneratorCleanupPending` |
| [`traversal`](../../../packages/universe/src/concurrency/traversal.telos) | `CancellableIter`, `cancellable(_, _)`, `checkpointed(_, _)` |
| [`concurrent_map`](../../../packages/universe/src/concurrency/concurrent_map.telos) | `mapConcurrent(_, limit, transform, consume)`, `mapUnordered(_, limit, transform, consume)`, `forEachConcurrent(_, limit, action)` |
| [`turn`](../../../packages/universe/src/concurrency/turn.telos) | `Turn` |
| [`executor`](../../../packages/universe/src/concurrency/executor.telos) | `Executor`, `ExecutorSnapshot`, `Runnable`, `Scheduler`, `ExecutorTrace`, `ExecutorEvent`, `ExecutorState`, `ExecutorCause` |
| [`observation`](../../../packages/universe/src/concurrency/observation.telos) | `ExecutorInspection`, `ExternalInterest`, `WaitSnapshot`, `WaitKind`, `WaitDependency`, `WaitCycle`, `WaitProgress` |

A fiber owns a suspended stack. A driver decides when it may enter. A
producer owns settlement, a scope or supervisor owns its children, and a
channel owner controls closure. These rights can be delegated separately.
For example, sharing a task permits joining it, while requesting cancellation
of that task requires its owner. Copying a handle shares its state.

Execution is cooperative. Ordinary instructions carry no time slice or
fairness guarantee. A computation can retain control until it transfers,
waits, returns or raises. A committed wake makes work eligible to resume.
It need not run before the operation that produced the wake returns.

## 2. Fibers and explicit transfers

### Direct calls and continuations

`Fiber(body)` creates an unentered computation. A direct `call` starts it or
resumes a yield. `Fiber.yield(value)` hands a value to the caller and the
next `call(with: value)` supplies the result of that yield. A suspension
keeps `isDone` false. Return and uncaught failure are terminal. Protected
`try` entry allows the caller to inspect failure through `error` and
`raised`. `Fiber.current` identifies the running fiber.

A direct call cannot enter a stack reserved by the scheduler or a
continuation. Scheduled code relinquishes its turn through `System.yield()`.
A raw value yield requires a caller able to receive it. Transfers must
respect [native frame restrictions](../lang/diagnostic/runtime-exceptions.md).

`Execution.create(body)` returns a fresh `Continuation` without entering
the body. The result of `resume()` or `discontinue(cause)` separates refusal
to enter from the outcome of an accepted entry.

| Result | Effect on the right to enter |
|---|---|
| `Error(Consumed)` | The right is already spent or in use. |
| `Error(NotStarted)` | Discontinuation before first entry leaves the fresh right usable. |
| `Error(Refused(cause))` | The driver refused entry. The original right remains usable. |
| `Ok(Suspended(next))` | All aliases of the old right are spent. Only the successor can continue. |
| `Ok(Returned)`, `Ok(Failed(cause))` | The guest terminated. There is no successor. |

A successful entry consumes its right before guest code runs.
`Execution.suspend()` returns control to the immediate driver.
Discontinuation raises at that suspension site. A handler can recover and
an `ensure` block can suspend again. The driver must examine the resulting
stop even during unwinding.

### Typed requests, coroutines and generators

`Next<Q, R>.create` supplies a private `Port<Q>` to the body. Only the running
producer can use it. A successful drive yields a `Step<Q, R>`:

- `emit(request)` produces `Suspended(request, next)`. Resuming the successor
  allows the producer to continue.
- `ask<A>(build)` constructs a request with a one-use `Reply<A>` after
  suspension. Each request chooses its own answer type. A builder failure
  is injected into the suspended body. `tryReply` commits at most one
  answer and returns false after commitment or revocation. The consumer
  must still resume the successor. Premature resume returns
  `ResumeError::AwaitingReply` without consuming it.
- A raw suspension produces `Unrequested(next)`. It preserves the right to
  resume or discontinue without inventing a request.
- `Returned(result)` and `Failed(cause)` close the port. Discontinuation
  can abandon an unanswered request and revoke its reply.

`Coroutine<Y, S, R>` starts once. A `YieldPort<Y, S>` emits a `Y` and
receives the next `S` via `resume(input)`. Parameterless `resume()` advances
an unrequested suspension or retries entry after an answer was committed.
Reentrant entry is refused. `Generator<Y, R>.next()` starts on first pull
and supplies `Unit` to subsequent yields.

Closing before start drops the entry. Closing a suspended body injects a
private error. If that same error escapes, the stop is `Closed`. Recovery
can instead return a result, raise another failure or yield during cleanup.
Only `Returned`, `Failed` and `Closed` are terminal. Repeated close after
termination returns the retained stop.

[Concurrent iteration](concurrent-iteration.md) specifies the exclusive
`Generator.withItems` scope, pending cleanup obligations and
`YieldPort.yieldAll` for ports whose reply type is `Unit`.

## 3. Futures and notifications

A pending `Future<T>` can settle at most once. `Future.value` and
`Future.error` start settled. Any number of observers share that outcome.

| State | `isReady` | `value` | `outcome` | `await` |
|---|---|---|---|---|
| Pending | false | `None` | `None` | Wait for settlement |
| Fulfilled | true | `Some(v)` | `Some(Ok(v))` | Return `v` |
| Rejected | true | `None` | `Some(Error(e))` | Raise the failure |

`settleValue` and `settleError` return the same future and ignore late
attempts. `CompletionSource<T>.tryResolve` and `tryReject` return true only
for the winning attempt. Its `future` exposes settlement. Its stable
`observation` and a future's `observe` expose `FutureView<T>`, with read,
wait, subscription and transformation operations only. View transformations
also return views.

Settlement publishes the outcome before notifying listeners. Registering
on a settled input invokes `subscribeReady`'s callback synchronously before
returning the subscription. A pending registration becomes delivered before
invoking its callback or waking its waiter. `detach()` succeeds once only
while active, including for a later listener in the current notification
batch. It withdraws that listener alone. Both delivered and detached handles
are inactive. Only explicit withdrawal sets `isDetached`. A failing listener
in a settlement batch cannot suppress subsequent notifications.

A pending root await drives system work and external events until the
target settles or progress runs out. A stalled drive raises and may report
unhandled scheduler failures recorded during that drive. Earlier unrelated
failures do not become the target's rejection. An executor job parks through
its turn. A scheduled waiter uses a fresh park generation so a stale wake
cannot resume a later wait. A bound producer cannot await its own pending
result.

| Operation | Contract |
|---|---|
| `Future.async` | Schedules a producer. Only terminal return or failure settles the result, including when the producer suspends repeatedly. |
| `map`, `then`, `flatten` | Map transforms a success. Then adopts a returned future. Flatten adopts the inner future. Input failure bypasses success callbacks. |
| `catch`, `recoverWith` | On rejection, compute a replacement value or adopt a replacement future. Success passes through. |
| `inspectFailure` | Observe a rejection once. Successful observation forwards it. A thrown observer failure supersedes it. |
| `all` | Return values in input order or reject on the first observed failure. |
| `allSettled` | Return every outcome in input order, including rejections as data. Both collection operations fulfill an empty input with an empty list. |
| `race` | First observed settlement wins. Already settled inputs are considered in list order. Empty input returns a future rejected with `ArgumentError`. |
| `timeout` | Negative durations raise `ArgumentError`. A ready future wins immediately. Otherwise the input competes with a timer. Timer victory rejects the observation with `TimeoutError`. |

Transform callbacks can suspend. Even with a ready input, a scheduled
transformation may still be pending when the call returns. Race and timeout
withdraw losing interests without cancelling other producers. A source
victory cancels the timeout's timer.

## 4. Failure occurrences

A returned `Error` or `Result::Error` can be an ordinary successful value.
A thrown guest failure may carry a captured `Raised` occurrence in addition
to its error. Supplying an error as rejection data creates no throw site.

When a future forwards a rejection, it preserves the winning occurrence
where available. This applies to adoption, failure passthrough, the first
failure of `all`, the winner of `race`, and an input winning a timeout.
A newly thrown callback failure carries its own occurrence. Awaiting a
captured failure rethrows it at the await boundary. Inspecting `outcome`
or joining a task as data does not raise that failure.

`Fiber.raised`, `Continuation.raised`, `Next.raised`, `Coroutine.raised`,
`Generator.raised`, `Future.raised`, `FutureView.raised`,
`Task.raised`, `TaskScope.raisedAt` and `ServiceFailure.raised` expose
optional evidence. A failed continuation records the occurrence on the
right used for that terminal drive. These APIs do not change the language
catch rules or make fatal VM faults recoverable.

## 5. Cancellation, tasks and service ownership

### Requests and waits

A `CancellationSource` issues a request through `requestCancellation` and
shares its `CancellationToken`. The first request fixes the reason and the
identity of the cancellation error. Later requests return false. Reasons
are `Explicit`, `ScopeClosed`, `SiblingFailed`, `DeadlineExceeded` or
`Custom(description)`. A linked child inherits the original condition.
A distinct error with the same message does not acknowledge the request.

`checkpoint()` raises an outstanding request unless masked. `masked(body)`
defers this token's cancellation points on the current fiber, supports
nesting and restores the previous mask on exit. The request remains visible
through `isRequested` and `reason`. The next unmasked checkpoint observes it.
Public `subscribe` callbacks run in scheduled turns, so a callback failure
cannot interrupt propagation to other waiters.

`token.await(future)` and `token.awaitObservation(view)` check cancellation
on entry. An already requested, unmasked token wins this check even for a
ready input. During a pending wait the first committed event wins. An input
that settled first keeps its outcome even if cancellation arrives before
the waiter resumes. A request that won withdraws this observer and leaves
the producer and other observers intact. Both interests are released on exit.

### Child lifecycle

A `TaskId` pairs a distinct `TaskScopeId` with a zero-based admission
sequence local to that owner. A task handle grants no start, settlement or
cancellation authority. The owner can target one child without closing
sibling admission. A foreign handle grants no authority.

| State | Meaning |
|---|---|
| `Created` | A child exists but has yet to receive a runnable turn. Pending cancellation can finish it here. |
| `Runnable` | Submitted for entry. The child's token is checked before its body runs. |
| `Running` | Entered, including waits, resumption and cleanup. |
| `Finished` | Terminal. The owner processes failure and capacity before publishing the join result. |

`TaskSnapshot` samples identity, state and requested cancellation separately.
A request alone does not determine the outcome. Returning normally yields
`Succeeded(value)`, including when a handler recovers. The child's escaping
cancellation condition yields `Cancelled(reason)`. Another escaping error
yields `Failed(cause)`. Withdrawal before start publishes cancellation
without entering the body.

`join()` returns the shared `TaskOutcome<T>`. `join(token)` permits the
observer to withdraw. `observation` gives a `FutureView<TaskOutcome<T>>`.
Self-join and self-observation are refused. `await` returns the success
value or propagates failure or the original cancellation condition.
Joining cannot remove an owner's failure report.

### Scopes

`TaskScope.run` owns children until all accepted work finishes. Body exit
closes admission. Normal return drains children without requesting
cancellation. Exceptional exit requests shutdown. In an ordinary scope a
child failure requests sibling cancellation and closes admission. Cleanup
failures are recorded in observation order. After draining, an independent
body failure takes precedence. Otherwise the first child failure propagates
if the body returned or raised the scope's cancellation condition.

- `bounded(limit, pending: bound, run: body)` requires a positive live
  limit and a nonnegative pending bound. The body occupies no child slot.
  Waiting and cleanup retain live slots. Pending work is accepted in FIFO
  order. Withdrawing a pending child preserves the order of survivors.
- Only the scope body may block for capacity. A child calling blocking
  spawn when all live slots are occupied is refused, even if the pending
  queue has room. `trySpawn` and `trySpawnCancellable` can use pending
  capacity and return `None` for closed or full scopes without retaining work.
- `spawnCancellable` passes the linked child token to the body. Cancelling a
  scope withdraws pending children, wakes a blocked producer and requests
  cancellation of started children. They still owe terminal reports.
- `collect` keeps independent children running after a sibling fails and
  returns all outcomes in input order. Executor-backed collection copies
  the work list at submission.
- `submit` schedules the body and its children on the supplied executor and
  returns a view. An external driver may use `runUntil`. A job on that
  executor awaits the view without recursively driving it. Graceful
  executor closure preserves previously accepted pending admissions.
- A linked parent already cancelled at entry prevents the body from
  starting. The link lasts through draining and is detached on exit.
  A timeout starts on entry to the scope body, including the first body
  turn of a submitted scope. Negative durations raise `ArgumentError`.
  Zero refuses entry. Expiry requests `DeadlineExceeded` and still waits
  for cleanup. Thus a deadline does not bound total elapsed time.

### Services

A `ServiceSupervisor` owns independent services until explicitly closed.
A service failure records a `ServiceFailure` in completion order. Siblings
continue and replacements require fresh admissions. `failureCount` and
`failureAt` read history. `takeFailure` claims the next unreported failure.

Group cancellation stops admission and signals services. `close()` stops
admission, waits for termination and claims remaining failure reports once.
It does not itself request cancellation. A service cannot close its own
supervisor. Closing a supervisor on a supplied executor leaves the executor
and unrelated jobs under their existing owner.

## 6. Scheduling and shutdown

### System driver and time

`System.schedule` enqueues eligible work without entering it inline.
`System.yield()` lends one ready turn on the root, delegates to the active
executor turn in a job, and otherwise requeues scheduled work at the FIFO
tail. `Task.yield()` uses the same operation. `runOne` and `runReady(limit)`
drive at most one or a positive number of ready turns. `runUntilIdle`
does not wait for a future timer. `runScheduled` drains queued work and
live external sources before reporting unhandled scheduled failures.

`System.sleep(duration)` returns a `Future<Unit>`. `Backoff.delayFor(i)`
uses a zero-based retry index. A negative index raises `ArgumentError`.
The `none` policy yields zero. `fixed` requires a nonnegative duration.
`exponential(initial, maximum)` requires
`0 <= initial <= maximum` and doubles from the initial delay up to the cap.
`waitBefore` returns immediately for zero and otherwise awaits the timer.

### Programmable executor

`Executor(scheduler, budget: n)` requires a positive checkpoint budget.
`Executor.fifo()` uses FIFO order and a budget of 64. `spawn` admits a job
and returns a `FutureView` before entering the body. The job publishes its
result after cleanup. A job can yield repeatedly, park, or finish.

A `Turn` belongs to the executing fiber. `yield()` offers a new scheduling
decision. `checkpoint()` charges one unit and yields on exhaustion.
`waiting(label, operation)` accepts 1 to 128 characters and restores the
enclosing label on return or failure. A parked wait becomes eligible only
on wake. Registration must preserve a wake even if it occurs immediately.

A custom `Scheduler` receives opaque `Runnable` tickets through `enqueue`
and chooses one through `next`. A ticket identifies one admission, including
each resumption. The job retains its original identity. The driver alone
may redeem a ticket. Policy callbacks run without suspension and cannot
submit to or recursively drive that executor. Arrivals during a decision
are deferred to the next decision.

Withholding eligible work, returning a foreign or spent ticket, or raising
during selection faults the policy. The executor retains outstanding work.
`recover(scheduler)` requires an inactive faulted executor. It revokes the
old tickets and reissues live admissions without restarting job bodies.

| Executor operation | Stopping condition and result |
|---|---|
| `runOne()` | Poll without blocking. Return true if a turn ran. |
| `runReady(limit)` | Stop at the positive turn limit or the first unsuccessful step. Return turns entered. |
| `runUntilIdle()` | Drain immediately available work. Jobs may remain parked. A perpetually yielding job can prevent return. |
| `runUntil(view)` | Return or raise the target outcome. Raise if progress stops while the target is pending. |
| `run()` | Return true when all jobs finish, false if work remains without a live source of progress. The caller can supply input and retry. |
| `closeReady(limit)` | Close admission and drive at most the positive ready-turn limit. |
| `close(timeout: duration)` | Reject negative durations. Zero closes admission without driving. On observed expiry start no further turns. |
| `close()` | Close admission and drive as for `run()`. |

A root drive can service system producers and external events. A nested
driver must return control when progress requires its parent. Closing
prevents new submissions. Closed means closing with zero active jobs.
All close forms return whether the executor is closed. A false result
preserves outstanding jobs for a later drive. Expiry cannot interrupt an
entered turn or cancel accepted work.

### Observation

`snapshot` reports counts, closure state and policy fault. `pendingWaits`
copies live wait numbers without assigning priority. `enableTracing` starts
a fresh positive-capacity window. Event numbers continue across windows.
Overflow evicts the oldest event and increments `dropped`. Each event ties a
job and cause to the before and after states and optional arrival and wait
numbers. Disabling tracing releases the window. Frozen traces remain valid.

`inspect` samples one executor without driving it. Job and wait identifiers
are local to that executor. Target, resource and owner identifiers allow
correlation without retaining those objects. A wait's operations and
resources correspond by position, including repeated alternatives.
Dependencies connect jobs to targets and optional known producers. External
interests require matching target identity. `nextDelay` is the least known
remaining delay among matched interests at sampling time.

The first applicable row determines the sample's `WaitProgress`.

| Condition | Classification |
|---|---|
| Policy fault | `Unknown` |
| No active jobs | `Idle` |
| Ready or running work | `Runnable` |
| Matched external interest | `External` |
| Unresolved dependency evidence | `Unknown` |
| Remaining parked work | `Quiescent` |

A `WaitCycle` identifies a cyclic strongly connected component. Its flags
include reachable runnable, external, unknown and cancellable paths.
A missing producer may be outside the executor. A cycle alone cannot prove
deadlock, and a possible escape cannot guarantee completion.

## 7. Communication and distribution

### Channels and selection

`Channel<T>(capacity: n)` requires a nonnegative capacity. Zero requires a
rendezvous. A positive capacity buffers values in FIFO order. Share a
`Sender<T>` or `Receiver<T>` to delegate one direction. Only the channel
owner closes admission. Each accepted item goes to at most one receiver.
A successful send acknowledges acceptance, independent of processing.

| Operation | Success | Temporarily unavailable | Closed |
|---|---|---|---|
| `send(value)` | `Sent` | Wait | `Closed(value)` |
| `trySend(value)` | `Sent` | `Full(value)` | `Closed(value)` |
| `receive()` | `Received(value)` | Wait | `Closed` after drain |
| `tryReceive()` | `Received(value)` | `Empty` | `Closed` after drain |

Waiting peers are matched in FIFO order among eligible interests. Taking
from a full buffer reserves the freed slot for the eligible waiting sender
before waking it. `close()` succeeds only once. It refuses pending sends
with their original values and preserves accepted values for draining.
Cancellable operations check the token before attempting the transfer.
Cancellation of an open wait removes its interests. It cannot reverse an
already committed transfer.

`ChannelSelector<R>` stores reusable `onSend`, `onReceive`, `onReady` and
`onObservation` cases. Future cases observe a `Result<T, Error>` without
consuming the future. A scan starts in registration order, then rotates to
the case after the last winner. A selection cannot satisfy its own send
with its own receive. At most one case commits. Losing interests are
withdrawn before the winning mapper runs. A mapper failure leaves the
transfer committed. Settled futures and closed endpoints remain eligible.

`trySelect()` returns `None` without leaving registrations if no case wins.
`select()` requires at least one case and parks when necessary. Cancellation
can withdraw a pending selection without cancelling its input producers.

The [receiver cursor](concurrent-iteration.md#receiver-and-cooperative-traversal)
uses a waiting receive per pull. The channel owner retains closure authority.

### Broadcast and latest state

`Broadcast<T>` requires positive capacity. Each subscriber starts at the
next publication, including a blocked publication still awaiting admission.
Publications with no subscribers retain no history. The slowest attached
cursor bounds progress. A full buffer makes `tryPublish` return `Full(value)`
and `publish` wait. Detach releases that cursor's unread backlog. Closure
rejects further publication and lets attached subscribers drain.

`Latest<T>` retains one `Versioned<T>` even without subscribers. Each
publication increments the version starting at one, including equal values.
A subscriber's first read sees the current version if present. Subsequent
reads wait for an unseen version or closure. A slow reader can skip
intermediate updates. A version gap measures coalescing. Reading `current`
does not advance a subscriber. Both distribution types refuse new
subscriptions after closure. Detaching a subscription ends its reads.

## 8. Synchronization

- **Semaphore.** Capacity must be positive and each request must be between
  one and capacity inclusive. A grant reserves the entire count in FIFO
  order. A smaller probe cannot bypass a queued predecessor.
  `tryWithPermits` returns `Busy` without invoking the body or
  `Granted(result)` after entry. Reservations survive suspension and are
  released on return or failure. Cancellation can withdraw a queued
  request. A cancellation observed after grant releases the reservation.
- **Mutex.** `withLock` serializes callbacks on the protected value.
  Ownership follows the current fiber across waits and ends on every exit.
  Recursive acquisition raises even through `tryWithLock`. A competing
  probe returns `Busy` or `Acquired(result)`. Other aliases to the value
  remain outside this protocol.
- **Barrier.** A positive fixed party count determines each generation.
  Each registration permits one outstanding arrival. The last arrival
  advances the generation and receives `Released(generation, true)`.
  Peers receive the same completed generation with false. Registrations
  are reusable after release. Unmasked cancellation or abandonment before
  release breaks that generation for all participants. The first reason
  persists in `Broken`. Only an open broken barrier can reset. Reset
  advances the generation and invalidates all registrations. Close breaks
  the current round and permanently prevents registration and reset.

## 9. Conformance references

The following source fixtures specify observable cases for review. Their
presence does not establish a passing run.

| Boundary | Fixture |
|---|---|
| Single-use entry and suspension during cleanup | [Execution continuations](../../../telos-core/tests/fixtures/language/concurrency/execution_continuations.telos) |
| Reentrant listener delivery | [Observer batches](../../../telos-core/tests/fixtures/language/concurrency/future_observer_batch.telos) |
| Captured failure propagation | [Async winners](../../../telos-core/tests/fixtures/language/concurrency/occurrence_async_winners.telos) |
| Linked cancellation and cleanup | [Structured cancellation](../../../telos-core/tests/fixtures/language/concurrency/structured_cancellation.telos) |
| Accepted work during shutdown | [Executor bounds](../../../telos-core/tests/fixtures/language/concurrency/structured_executor_bounds.telos) |
| Policy refusal and recovery | [Policy faults](../../../telos-core/tests/fixtures/language/concurrency/scheduler_policy_fault.telos) |
| Wait graph interpretation | [Inspection graph](../../../telos-core/tests/fixtures/language/concurrency/inspection_graph.telos) |
| Competing communication interests | [Selection](../../../telos-core/tests/fixtures/language/concurrency/communication_selection.telos) |
| Subscription delivery | [Distribution](../../../telos-core/tests/fixtures/language/concurrency/communication_distribution.telos) |
| Reservations and ownership | [Locks](../../../telos-core/tests/fixtures/language/concurrency/communication_locks.telos) |
| Repeated rendezvous | [Barrier](../../../telos-core/tests/fixtures/language/concurrency/communication_barrier.telos) |
