# Writing a scheduler in Telos

[Design index](../README.md) · 23 · Proposed contract

## A package-level proof of programmability

Build two independent policies as ordinary Telos packages. Their only privileges are public execution rights, the events they own and the clocks supplied at construction. No native declaration, environment switch, internal module import or scheduler name check may be required.

### Deterministic simulation

A simulation owns a monotonic logical clock, a ready deque and a deadline heap. The existing [ManualClock](../../../../../packages/universe/src/time/testing.telos) can supply instants and controlled advances. The driver must use it for both deadline creation and comparison. Its requests include `Delay(duration, reply)` and `ReadTime(reply)`. A delay reply expects `Unit` and a time reply expects an instant for that clock. The [typed port](../typing/14-typed-replies.md) packages each reply.

```text
while obligations remain
    service up to D events already due at logical now
    if ready has a live right
        run the oldest turn
        install any resulting wait
    else if a live timer exists
        advance logical now to its earliest deadline
    else
        report quiescence with the unfulfilled requests
```

At time 0 admit A, B and C. A requests 7 ticks, B requests 2 and C requests 7. B becomes ready at 2 and requests another 5. With equal deadlines ordered by insertion, at 7 the expected wake order is A, C, B. Cancel C's interest before advancing and the order becomes A, B. No wall-clock sleep is involved. A pending non-timer external interest requires a supplied event or a pending result to the test driver. Never synthesize a value just to terminate.

### Frame-based driver

An embedding loop calls `runReady(2)` once per frame. Queue A, B and C. A requests the next frame. B yields voluntarily. At frame end C and B remain ready. At the next boundary publish A's wake to the tail. Run C, then B. A is first on the following frame if no other changes occur. Frame waiting is distinct from tail yield and from a user-visible generator result.

The driver must return to the embedding loop without sleeping. Two turns bound the count of dispatched items. They cannot bound the duration of arbitrary guest code. Refuse recursive frame entry while the previous decision is unfinished.

## Trade and observation

Logical time makes state transitions reproducible and is inappropriate for measuring host latency. Frame limits preserve application control and can delay an already eligible task. Record clock identity, event order, turn limit and each chosen item. Replay a fixed workload twice with different physical runtime delays. The simulation trace must stay identical. The frame trace must preserve boundaries and must never consume an item from the default scheduler.
