# Future observation and settlement

[Design index](../README.md) · 25 · Proposed contract

## Public rights

A future observes one eventual result. A completion source owns the right to publish it. Many observers may retain the same future. No observer owns the computation merely by receiving its result handle.

| Operation | Contract |
|---|---|
| `Future.value(v)` and `Future.error(e)` | Construct settled observations, without running a task |
| `isReady` | True for any terminal state |
| `value` | `Some(v)` for success, including a successful optional absence. Otherwise `None`. |
| `outcome` | Nonthrowing projection of pending or one result. Preserve underlying failure provenance privately. |
| `await` | Return success, propagate the correct failure, or register one interest while pending |
| `subscribeReady(callback)` | Create one detachable interest. Preserve documented immediate delivery for an already ready receiver. |
| `CompletionSource<T>.future` | Return the same observation on every read |
| `tryResolve(v)` and `tryReject(e)` | Return true only for the first successful commit |

The current [Future](../../../../../packages/universe/src/concurrency/future.telos) also permits manual settlement. Keep that compatibility path during migration. Introducing a read-only observation requires an actual restricted view or distinct object. Merely returning the same mutable class under a different alias cannot prevent settlement through a cast. See [migration](../delivery/45-migration.md).

## Settlement sequence

Use one authoritative private state with pending, fulfilled, explicitly rejected and captured-raise cases. A pending instance owns registrations in subscription order. The first settlement stores the terminal outcome, exchanges the pending list for an empty one and freezes the winning identity before delivery. A losing attempt changes nothing. Publish readiness once. Keep callbacks and values rooted while detaching the list.

Each interest transitions from active to delivered or detached exactly once. Consume its target before invoking the applicable action. Detach after delivery is a no-op returning false. Detach before delivery releases the target, captured callback and detach hook. A retained tombstone contains no stack reference. The [current subscription](../../../../../packages/universe/src/concurrency/subscription.telos) uses string tags with independent optional fields. Prefer these ordinary sums.

```telos
data Target {
  Waiting(_ wake: Wake)
  Callback(_ action: () -> Unit)
}

data Interest {
  Active(_ target: Target, _ detach: () -> Unit)
  Delivered
  Detached
}
```

A callback added during delivery sees a settled receiver. It may observe readiness immediately. It cannot mutate the detached batch or cause duplicate delivery. Preserve a legacy synchronous callback's entry behavior. Handle each callback failure separately so later committed notifications are serviced, and route the failure to its owner. Never run an arbitrary user callback inside the state mutation itself.

Typed interest states preclude an active callback without a target and remove string comparisons. They can add allocations. Measure pending registration separately from a ready read. Test nested subscription, detach of the next listener, callback raise, alias settlement, a callback triggering GC and two waiters that wake in registration order.
