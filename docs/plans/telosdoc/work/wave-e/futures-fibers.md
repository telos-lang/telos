# WIP — futures, completion sources, subscriptions, and fibers

**Targets:**

- `packages/universe/src/concurrency/future.telos`
- `packages/universe/src/concurrency/completion_source.telos`
- `packages/universe/src/concurrency/subscription.telos`
- `packages/universe/src/concurrency/fiber.telos`

**Status:** first production-shaped draft

## Concurrency abstraction model

Public documentation should establish the ownership split first:

```text
Future<T>
  consumer-visible settle-once outcome

CompletionSource<T>
  producer-side manual settlement

FutureSubscription
  detachable readiness-notification registration

Fiber
  low-level cooperative execution context
```

Most application code should begin with `Future`, not `Fiber`.

---

## `Future<T>`

### Suggested module comment

````telos
//! Settle-once asynchronous outcomes and composition.
//!
//! [`Future<T>`] represents an eventual value or raised error. Futures can be
//! awaited, transformed, chained, recovered, combined, raced, and timed out.
````

### Declaration comment

````telos
/// A settle-once value representing the eventual outcome of asynchronous work.
///
/// A future begins pending and settles exactly once as either:
///
/// - fulfilled with a value of type `T`; or
/// - rejected with an [`Error`].
///
/// Once settled, its outcome does not change.
///
/// ## Waiting and composition
///
/// `await` suspends the current execution until the future settles. A
/// fulfilled future returns its value; a rejected future re-raises its error.
///
/// Prefer composition methods such as `map`, `then`, and recovery operations
/// when asynchronous work should remain represented as a future rather than
/// being awaited immediately.
///
/// ## Creating asynchronous work
///
/// `Future.async` runs a callable asynchronously and returns a future for its
/// eventual result. Use [`CompletionSource`] when another producer needs to
/// settle a future explicitly.
///
/// @typeparam T — Fulfilled value type.
export class Future<T> {
  ...
}
````

### Construction

````telos
/// Creates a pending future.
init Self()

/// Creates an already-fulfilled future containing `v`.
init Self.value(_ v: T)

/// Creates an already-rejected future containing `e`.
init Self.error(_ e: Error)
````

### State observation

````telos
/// Returns whether this future has settled.
isReady -> Bool

/// Returns the fulfilled value, when available.
///
/// Pending and rejected futures both return `None`.
value -> Option<T>

/// Returns the complete settled outcome.
///
/// @returns `Some(Ok(value))` when fulfilled, `Some(Error(error))` when
/// rejected, or `None` while pending.
outcome -> Option<Result<T, Error>>
````

`value` deliberately cannot distinguish pending from rejected; use `outcome` when that distinction matters.

### Settlement members

`settleValue` and `settleError` are currently public source members even though `CompletionSource` is the intended producer abstraction. Their docs should be precise but not encourage casual multi-owner settlement:

````telos
/// Fulfills this future with `v` when it is still pending.
///
/// If the future has already settled, this call has no effect.
///
/// @returns This future.
settleValue(_ v: T) -> Future<T>

/// Rejects this future with `e` when it is still pending.
///
/// If the future has already settled, this call has no effect.
///
/// @returns This future.
settleError(_ e: Error) -> Future<T>
````

### BLOCK-E1 — public settlement versus `CompletionSource` ownership

The conceptual API says `CompletionSource` is producer-side manual settlement, but `Future` itself currently exposes public `settleValue` / `settleError`.

Before production docs are finalized, decide whether:

1. direct Future settlement is intentionally public and CompletionSource is only an ownership/convenience wrapper;
2. settlement methods should become internal/private;
3. a capability split is intended but not yet implemented.

The type-level documentation should not claim producer exclusivity for `CompletionSource` while public Future settlement remains available.

### `await`

````telos
/// Suspends until this future settles.
///
/// @returns The fulfilled value.
/// @raises Error — Re-raises the rejection error when this future is rejected.
await -> T
````

Do not mention root-fiber scheduler pumping, park generations, or registration internals in public Telosdoc.

### `Future.async`

````telos
/// Runs `action` asynchronously and returns a future for its outcome.
///
/// A normal return fulfills the future with the returned value. A raised
/// `Error` rejects the future.
///
/// @typeparam U — Result type returned by `action`.
Self.async<U>(_ action: () -> U) -> Future<U>
````

### `map`

````telos
/// Transforms a fulfilled value while preserving rejection.
///
/// `callback` is invoked only after fulfillment. If it returns normally, the
/// returned future is fulfilled with the transformed value. If it raises an
/// `Error`, the returned future is rejected with that error.
map<U>(_ callback: (T) -> U) -> Future<U>
````

### `then`

````telos
/// Chains another future-producing operation after fulfillment.
///
/// `callback` is invoked only after fulfillment. The future it returns is
/// adopted by the returned future. Rejection propagates without invoking the
/// callback.
then<U>(_ callback: (T) -> Future<U>) -> Future<U>
````

### Recovery

````telos
/// Recovers from rejection by producing an alternative future.
///
/// The callback is invoked only for a rejected future. Fulfillment propagates
/// unchanged.
recoverWith(_ callback: (Error) -> Future<T>) -> Future<T>
````

Verify whether there is also a synchronous `recover` member later in the file before final promotion; only live source members should be documented.

### `flatten`

````telos
/// Flattens a future whose fulfilled value is another future.
///
/// Rejection at either level rejects the returned future.
Self.flatten<U>(_ nested: Future<Future<U>>) -> Future<U>
````

### `all`

````telos
/// Returns a future fulfilled with all input values once every input fulfills.
///
/// Result values preserve input order. The first input rejection observed by
/// the aggregate rejects the returned future and detaches the remaining
/// readiness subscriptions.
///
/// An empty input list returns an already-fulfilled future containing an empty
/// list.
Self.all<U>(_ inputs: List<Future<U>>) -> Future<List<U>>
````

### `allSettled`

````telos
/// Returns a future containing every input's final outcome.
///
/// The result list preserves input order and contains `Ok`/`Error` values
/// rather than rejecting merely because one input rejected.
Self.allSettled<U>(_ inputs: List<Future<U>>)
  -> Future<List<Result<U, Error>>>
````

### `race`

````telos
/// Returns a future that adopts the first input outcome observed to settle.
///
/// Remaining readiness subscriptions are detached after a winner is chosen.
/// An empty input list returns an already-rejected future containing an
/// `ArgumentError`.
Self.race<U>(_ inputs: List<Future<U>>) -> Future<U>
````

### `timeout`

````telos
/// Returns a future that mirrors this future unless the timeout expires first.
///
/// If the timeout expires first, the returned future is rejected with
/// `TimeoutError`.
///
/// @raises ArgumentError — Immediately when `duration` is negative.
timeout(_ duration: Duration) -> Future<T>
````

Use `@raises` only for the immediate negative-duration `ArgumentError`. `TimeoutError` belongs in prose because timeout expiry rejects the returned future asynchronously rather than raising from the `timeout` call itself. The Telosdoc guide should eventually define a dedicated convention if deferred rejection needs structured metadata.

---

## `CompletionSource<T>`

### Module comment

````telos
//! Producer-side manual completion of futures.
````

### Declaration comment

````telos
/// Producer-side control for manually settling a `Future<T>`.
///
/// A completion source owns one pending future and exposes explicit attempts
/// to fulfill or reject it. Only the first successful settlement changes the
/// future; later attempts return `false`.
///
/// ## When to use
///
/// Use `CompletionSource` when adapting callback-, event-, resource-, or
/// externally driven work whose result arrives outside the normal return path
/// of [`Future.async`]. Give consumers the `future` and retain the completion
/// source on the producer side.
///
/// @typeparam T — Value type used to fulfill the managed future.
export class CompletionSource<T> {
  ...
}
````

### Members

````telos
/// Returns the future controlled by this completion source.
future -> Future<T>

/// Attempts to fulfill the future with `value`.
///
/// @returns `true` when this call performed the settlement; `false` when the
/// future had already settled.
tryResolve(_ value: T) -> Bool

/// Attempts to reject the future with `error`.
///
/// @returns `true` when this call performed the settlement; `false` when the
/// future had already settled.
tryReject(_ error: Error) -> Bool
````

---

## `FutureSubscription`

### Suggested module comment

````telos
//! Detachable future-readiness registrations.
````

### Declaration comment

````telos
/// A detachable registration for one future-readiness notification.
///
/// A subscription may represent a parked fiber wakeup or a callback
/// notification. Detaching an active subscription prevents future delivery
/// through that registration and releases the references retained by it.
///
/// Most application code encounters subscription handles only when it needs
/// explicit cancellation of a readiness registration.
export class FutureSubscription {
  ...
}
````

### Observation/detach

````telos
/// Identifier of this registration.
id -> Int

/// Returns whether this registration is still awaiting delivery.
isActive -> Bool

/// Returns whether this registration was explicitly detached.
isDetached -> Bool

/// Detaches this registration when it is still active.
///
/// @returns `true` when the active registration was detached; `false` when it
/// was already delivered or detached.
detach() -> Bool
````

### `deliver` visibility question

`deliver()` is public in current source but looks producer/runtime-internal. Public docs should not encourage arbitrary external delivery unless that is intended API.

### BLOCK-E2 — subscription construction/delivery surface

`FutureSubscription` exposes public constructors (`Self.fiber`, `Self.callback`) and public `deliver()`, while the conceptual abstraction is an internal registration handle returned by Future machinery.

Determine whether these should be internal or are intentionally public low-level APIs before documenting them as supported user construction/delivery mechanisms.

---

## `Fiber`

### Module comment

````telos
//! Low-level cooperative execution contexts.
//!
//! [`Fiber`] is the resumable execution primitive used beneath higher-level
//! asynchronous facilities such as [`Future`].
````

### Declaration comment

````telos
/// A lightweight cooperative execution context.
///
/// Telos fibers are single-threaded and non-preemptive. A running fiber keeps
/// control until it explicitly yields, awaits, returns, or raises.
///
/// A fiber owns a resumable computation. It can yield control explicitly and
/// later continue from the same execution point.
///
/// Fibers are the lower-level concurrency primitive beneath facilities such as
/// [`Future`]. Most application code should prefer futures unless it
/// specifically needs explicit cooperative control.
///
/// A terminated fiber cannot resume normal execution. Its terminal state and
/// error can be inspected through the public status properties.
export primitive class Fiber is Object {
  ...
}
````

This replaces the current misleading “low-level system interface for scheduling, I/O, garbage collection, and diagnostics” sentence. `Fiber` is not the general System interface.

### Construction / resume

````telos
/// Creates a fiber whose entry point is `body`.
primitive Self(_ body: Function) -> Fiber

/// Starts or resumes this fiber.
primitive call() -> Dynamic

/// Starts or resumes this fiber, supplying `value` to the suspended yield
/// point.
primitive call(with value: Dynamic) -> Dynamic
````

### Yield

````telos
/// Yields from the currently executing fiber to its caller or scheduler.
///
/// @raises CannotYieldAcrossNativeFrame — When suspension would cross an
/// active native callback frame.
primitive Self.yield() -> Dynamic

/// Yields `value` from the currently executing fiber.
///
/// @raises CannotYieldAcrossNativeFrame — When suspension would cross an
/// active native callback frame.
primitive Self.yield(_ value: Dynamic) -> Dynamic
````

### Current / abort / terminal state

````telos
/// Returns the currently executing fiber.
primitive Self.current -> Fiber

/// Aborts the active fiber with `error` and does not return normally.
primitive Self.abort(_ error: Error) -> Never

/// Returns whether this fiber has terminated.
native isDone -> Bool

/// Returns whether this is the root execution fiber.
native isRoot -> Bool

/// Returns the error that terminated this fiber, when termination was caused
/// by an error.
native error -> Option<Error>
````

### `try`

````telos
/// Starts or resumes this fiber in protected mode.
///
/// Normal yields/returns are delivered normally. If the resumed fiber
/// terminates with an uncaught `Error`, that error is delivered as the return
/// value instead of being re-raised into the caller.
native try() -> Dynamic

/// Starts or resumes this fiber in protected mode, supplying `value` to the
/// suspended yield point.
///
/// Uncaught fiber failure is delivered as an `Error` value rather than
/// re-raised into the caller.
primitive try(with value: Dynamic) -> Dynamic
````

The erased `Dynamic` result is intentional at this low-level surface: normal yielded/returned values and captured Error values share one runtime channel.

### Internal scheduler members

`resumeScheduled`, `preparePark`, `park`, `onComplete`, and `terminalValue` are internal and may keep implementation-focused comments. They should not shape the public Fiber summary.

## Concurrency documentation rules

- Lead Future docs with settle-once state and composition, not registration/scheduler implementation.
- Distinguish synchronous raising from asynchronous Future rejection.
- Keep producer and consumer roles clear even while direct `Future.settle*` remains public.
- Position Fiber below Future in the abstraction stack.
- Document subscription detachment consequences, not tombstone compaction or park-generation mechanics.
- Do not promise fairness, thread safety, cancellation propagation, structured concurrency, or execution parallelism unless those guarantees are explicitly ratified.

## Review flags

- `BLOCK-E1`: reconcile direct public `Future.settleValue` / `settleError` with CompletionSource producer ownership.
- `BLOCK-E2`: decide whether FutureSubscription constructors and `deliver()` are public low-level API or should become internal.
- `CONCURRENCY-AUTHORITY-RESOLVED`: accepted TDR-0026 owns cooperative single-threaded/non-preemptive Fiber semantics, Future as the library layer over Fiber, and `CannotYieldAcrossNativeFrame` as a catchable public restriction.
- `FUTURE-AGGREGATES-RESOLVED`: `all` rejects on the first observed rejection and preserves input order on success; `all([])` fulfills with an empty list; `race([])` returns an already-rejected future containing `ArgumentError`.
- `CHECK-TIMEOUT`: distinguish asynchronous timeout rejection from direct raised error in Telosdoc directive conventions.
- `FIBER-TRY-RESOLVED`: runtime `FiberConsumerMode::Try` delivers uncaught fiber failure as an `Error` value instead of re-raising; normal yield/return values use the same erased channel.
- `CHECK-FIBER-RESUME`: clarify invalid resume behavior after termination or illegal state if user-visible.
- `NO-SCHEDULER-MECHANICS`: root-fiber pumping, park generations, wake queues, registration compaction, and scheduling internals remain outside public entry-point docs.