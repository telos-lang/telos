# Planned Telosdoc — futures, completion, and fibers

Concurrency documentation should separate the **consumer abstraction** (`Future`), the **producer completion handle** (`CompletionSource`), and the **low-level execution primitive** (`Fiber`). That distinction is more useful than documenting scheduler internals.

## `Future<T>`

````telos
/// A settle-once value representing the eventual result of an asynchronous computation.
///
/// A future begins pending and settles exactly once as either:
///
/// - fulfilled with a value of type `T`; or
/// - rejected with an `Error`.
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
/// `Future.async` runs an action asynchronously and returns a future for its
/// eventual result. Use [`CompletionSource`] when another producer needs to
/// settle a future manually.
///
/// @typeparam T — Fulfilled value type.
export class Future<T> { ... }
````

High-value members:

````telos
/// Suspends until this future settles.
///
/// @returns The fulfilled value.
/// @raises Error — Re-raises the rejection error when this future is rejected.
await -> T

/// Runs `action` asynchronously and returns a future for its result.
///
/// A normal return fulfills the future; an `Error` raised by `action` rejects
/// it.
Self.async<U>(_ action: () -> U) -> Future<U>

/// Transforms a fulfilled value.
///
/// Rejections propagate unchanged. If `callback` raises an error, the returned
/// future is rejected with that error.
map<U>(_ callback: (T) -> U) -> Future<U>

/// Chains another asynchronous computation after fulfillment.
///
/// The callback is invoked only for a fulfilled source future. Its returned
/// future is adopted by the result. Rejections propagate without invoking the
/// callback.
then<U>(_ callback: (T) -> Future<U>) -> Future<U>

/// Returns a future that rejects if this future has not settled within
/// `duration`.
timeout(_ duration: Duration) -> Future<T>
````

## `CompletionSource<T>`

````telos
/// Producer-side control for manually settling a `Future<T>`.
///
/// A completion source owns one pending future and exposes explicit attempts
/// to fulfill or reject it. Only the first successful settlement changes the
/// future; later attempts return `false`.
///
/// ## When to use
///
/// Use `CompletionSource` when adapting callback-, event-, or resource-driven
/// code that receives its result outside the normal return path of
/// [`Future.async`]. Give consumers the `future` and retain the completion
/// source on the producer side.
///
/// @typeparam T — Value type used to fulfill the managed future.
export class CompletionSource<T> { ... }
````

High-value members:

````telos
/// The future controlled by this completion source.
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

## `Fiber`

````telos
/// A lightweight cooperative execution context.
///
/// A fiber owns a suspended/resumable computation. It can yield control
/// explicitly and later resume from the same execution point.
///
/// Fibers are the low-level execution mechanism used by higher-level
/// asynchronous facilities such as [`Future`]. Most application code should
/// prefer futures unless it specifically needs explicit cooperative control.
///
/// ## Yielding
///
/// `Fiber.yield` suspends the currently executing fiber and returns control to
/// its caller or scheduler. A later resume continues the same fiber.
///
/// A terminated fiber cannot resume normal execution. Its completion state
/// and terminal error can be inspected through the public status properties.
export primitive class Fiber is Object { ... }
````

High-value members:

````telos
/// Creates a fiber whose entry point is `body`.
primitive Self(_ body: Function) -> Fiber

/// Starts or resumes this fiber.
primitive call() -> Dynamic

/// Yields from the currently executing fiber.
primitive Self.yield() -> Dynamic

/// Returns the currently executing fiber.
primitive Self.current -> Fiber

/// Aborts the active fiber with `error` and does not return.
primitive Self.abort(_ error: Error) -> Never

/// Returns whether this fiber has terminated.
native isDone -> Bool

/// Returns the error that terminated this fiber, if termination was caused by
/// an error.
native error -> Option<Error>
````

## `FutureSubscription`

````telos
/// A detachable registration for one future-readiness notification.
///
/// Detaching an active subscription prevents its readiness notification from
/// being delivered and releases the references held by the registration.
///
/// Most application code receives or uses subscription handles only when it
/// needs explicit cancellation of readiness observation.
export class FutureSubscription { ... }
````

## Concurrency editorial rules

- Lead with settle-once semantics for `Future`; scheduler data structures are irrelevant to the consumer contract.
- Keep `await` behavior explicit: fulfillment returns, rejection raises.
- Separate `Future.async` from manual `CompletionSource` settlement so producer/consumer ownership is obvious.
- Position `Fiber` as a lower-level cooperative primitive. Do not make ordinary users learn parking generations, scheduler queues, or wakeup bookkeeping.
- Document cancellation/detachment at the handle that exposes it; do not explain registration tombstones or compaction.
- If stronger thread-safety, fairness, ordering, cancellation, or structured-concurrency guarantees are later ratified, document them only when they are actual public contracts.