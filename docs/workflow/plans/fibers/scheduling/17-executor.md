# Driving a computation

[Design index](../README.md) · 17 · Proposed contract

## Drive operations

An executor owns one live drive loop, its scheduler, event interface, registered interests and outstanding task obligations. A driver turn starts with an admitted item and ends at its next stop. A scheduling decision and a user-visible coroutine result may be separated by many turns.

| Proposed operation | Stops when | May block? |
|---|---|---|
| `runOne()` | At most one eligible turn has run, or a nonblocking check found none | No |
| `runReady(limit)` | A positive bound on turns is reached or current readiness is exhausted | No |
| `runUntilIdle()` | No immediately eligible work remains after checking due events | No |
| `runUntil(target)` | The target settles, progress becomes impossible, or the driver stops | Yes, only with eligible progress sources |
| `run()` | Owned work and eligible registrations have drained, shutdown finishes or an unresolved obligation has no way to progress | Yes, under the same rule |

Return enough information to distinguish work performed, pending external interest, quiescence and driver failure. A nonblocking drive does not reject a future just because its producer is delayed. Reject zero or negative turn limits before touching the queue. A self-replenishing queue can keep `runUntilIdle` busy indefinitely. Use `runReady` in a UI loop.

## Reference drive

```text
validate owner and enter driver
repeat
    if requested target has settled, return its outcome
    observe pending shutdown or host termination
    if the service interval expired or no runnable exists
        collect at most one bounded batch
        publish each delivery, checking the target after each commit
    if target has settled, return its outcome
    if the turn limit was reached, return progress
    select and validate one runnable
    if selected
        drive to its next stop
        commit that stop and any obligatory cleanup
        count the turn and repeat
    classify progress and the requested mode
    return if the mode requires it
    otherwise wait for an eligible event and repeat
leave driver on every exit
```

Host termination always retains its existing priority at VM boundaries. A completed target cannot excuse leaving a half-committed turn or an owned event without a root. Check again after each complete delivery before selecting an unrelated turn. An already settled target starts no driver. A scheduled task waiting inside a running executor suspends to its owner. Recursively pumping the same executor from that task is forbidden.

## Consequences

The [current pump](../../../../../packages/universe/src/system.telos#L125) couples an optional dequeue to waiting. Splitting operations lets a renderer perform bounded work and a root await finish promptly, at the cost of explicit termination predicates. A target that settles on turn one must return before the second unrelated runnable starts. Leave that item available for the next drive. With ten ready items and a limit of three, prove exactly three turns, then resume in the specified order. An event-only iteration consumes the event budget but no guest turn. To keep a nonblocking `runOne` or `runReady` bounded, permit one service batch per attempt to select a live turn. With no turn available after that batch, return progress and whether more events are buffered. `runUntilIdle` may continue with another attempt.
