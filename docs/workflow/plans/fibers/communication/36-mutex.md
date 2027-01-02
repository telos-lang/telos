# Mutual exclusion

[Design index](../README.md) · 36 · Proposed contract

## Meaning in cooperative code

A computation can inspect state, wait, then write an obsolete value after another task has modified it. A library mutex serializes participating operations across these waits. It cannot prevent unrelated code from mutating an aliased object. Keep access to the protected state behind the owning abstraction.

Propose `Mutex<T>.withLock<R>((T) -> R) -> R` and a nonblocking try form with a distinct busy result. Capture the active execution identity when acquiring. Use an ordinary closure and existing cleanup semantics to bound ownership. A callback may suspend while holding the lock. Its return can also leak a reference to T. The contract explicitly covers only cooperating users.

## Handoff

- If free and no predecessor has a reservation, set the owner before calling the body. Reject recursive acquisition by the same owner to avoid a wait on itself.
- Otherwise enqueue a [cancellable wait](../execution/08-waits.md). While suspended the waiter does not own T. Cancelling an open wait removes it without disturbing queue order.
- On release, choose the oldest eligible waiter. Reserve ownership and commit its wake before publishing the runnable. A newly arriving try operation sees busy even if the selected waiter has yet to run.
- If a selected task cannot enter the protected body, release its committed reservation through the same cleanup path. Never lose the lock between wake and entry. An old release right cannot unlock a later generation.
- Normal return, guest raise, non-local exit and observed cancellation run the release operation once. Release itself does not call arbitrary guest code or suspend. Never transfer ownership just because the current owner is waiting.

FIFO reservations cost metadata and can delay a short contender behind a long wait. They prevent repeated barging. Rejecting recursion makes mistaken lock reentry visible but does not solve dependency cycles across several locks. Prefer short critical sections. When several locks are unavoidable acquire them in one documented application order.

## Acceptance

Suspend A while it owns the lock, queue B and C, cancel B, then let A raise. C must enter once and see A's last committed write. Repeat with B cancelled after reservation, an immediate newcomer and a captured old release. Verify that the next try succeeds after all owners leave. Show that a nonparticipating alias can still mutate the object so tests do not claim static exclusivity.
