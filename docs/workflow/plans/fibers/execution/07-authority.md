# One-shot execution authority

[Design index](../README.md) · 07 · Proposed contract

## The invariant

For a live execution, at most one right can cause the next entry. The current execution has no independently usable resume right while running. A terminal execution can never run again. An external wake may only enable an eligible right. It may never enter user code directly.

Maintain one authoritative execution record. Model a right by stable execution identity, owner and a generation that cannot recur while old handles survive. Refuse further issuance on exhaustion or use a new identity. Check all parts even after recycling storage. Ordinary aliasing of a handle is permitted.

## Transition table

| Before | Successful action | After | Sole holder of next decision |
|---|---|---|---|
| Fresh | Reserve start | Queued | Executor, via one runnable |
| Fresh or manually suspended | Direct resume | Running | Current execution |
| Running | Enter a manual child | Blocked on child | Child turn owns the return destination |
| Running | Suspend to driver | Suspended | Driver holds the new continuation |
| Suspended | Bind wait | Waiting | Wait record holds the continuation |
| Waiting | Win and commit response | Queued | Owning executor |
| Suspended | Voluntary yield to executor | Queued | Owning executor |
| Queued | Redeem selected runnable | Running | Current execution |
| Suspended | Discontinue | Running during unwind | Ordinary handler and cleanup chain |
| Blocked on child | Receive user stop | Running | Restored caller |
| Running | Return or uncaught guest raise | Terminal | No new execution right |

The table describes logical states. Existing `New`, `Yielded`, `Parked(g)`, `Queued`, `BlockedOnChild`, `Done` and `Failed` are useful implementation precedents in [FiberStatus](../../../../../telos-core/src/heap/fiber.rs). Keep library wait metadata separate from VM validity. A queue holds only the executor's reserved form. A public runnable cannot expose the underlying continuation.

## Commit and refusal

Validate destination, current generation, entry shape, native floor and driver eligibility before consuming a right. Install the unique active owner before any reentry. Failure after entering user code consumes the right. No failure may revive it. A refused duplicate enqueue changes neither the original queue position nor sibling work.

A stale wake returns false. An explicit illegal control operation returns a classified refusal such as stale, terminal, wrong owner, busy or native boundary. Keep the diagnostic mapping with [T0274](../../../../../docs/workflow/tasks/universe/errors/universe.errors.fiber-errors.md). Competing aliases need a runtime check because immutable bindings do not imply unique ownership. The [OCaml continuation contract](https://ocaml.org/manual/5.3/effects.html) illustrates why preventing a second entry and guaranteeing eventual cleanup are separate obligations.

## Adversarial cases

Hold an old handle through two pauses. Attempt replay before and after GC. Try a direct resume while the task is waiting, duplicate the queue entry, cancel it, then issue the old wake. Count successful entries by generation. A corrupt internal duplicate must be diagnosable even if discarding it lets healthy siblings progress.
