# Cooperative fairness

[Design index](../README.md) · 22 · Proposed contract

## Cooperative guarantees

The default policy grants turns in [FIFO order](21-policy.md). If each admitted turn returns within a finite bound, policy callbacks return, the eligible set ahead is finite and event service is bounded, an admitted item eventually runs. With N entries ahead and at most B turns between event checks, it waits for at most N preceding live turns and bounded intervening checks under FIFO. No elapsed-time bound follows from queue order alone.

An unbounded CPU loop that never reaches a transfer point can still monopolize the VM. Document that limit. A watchdog or host step limit can end an execution attempt. It does not preserve a right to resume the stopped computation.

## Yield and checkpoints

- `Task.yield()` voluntarily ends the current managed turn and places its next right at the queue tail. With no sibling it can be selected again after the required event check. Outside a managed task report a classified misuse.
- `Fiber.yield(value)` transfers a user value to the current manual consumer. It cannot substitute for task yield. Code in a manually driven child needs an explicit managed wait path to relinquish work.
- `Task.checkpoint()` first observes eligible cancellation. Otherwise consume one cooperative unit. At exhaustion reset the budget for the next turn and yield. Replenish on entry to a fresh scheduled turn. Chaining ready operations inside one turn does not replenish it.
- New long-running Universe operations can document checkpoints between committed items. Never insert them while mutating a queue, validating a ticket, displacing an error or committing a channel transfer. Preserve existing APIs that promise immediate completion.

The default driver checks external events on idle and after at most B live turns. It delivers at most D events before giving a ready task an opportunity. Choose positive B, D and a checkpoint allowance by measurement. Record all three with a trace. An event-only flood must not starve runnable work.

## Boundary with host control

[ExecutionControl](../../../../../telos-core/src/vm/execution_control.rs) charges a bounded VM attempt. Preserve exact step, deadline, allocation and cancellation behavior. GC eligibility does not authorize a task switch. Implicit interruption would permit new mutations between ordinary instructions and change [flow reasoning](../typing/15-refinements.md). This plan grants no such transfer.

Tokio documents both [cooperative starvation](https://docs.rs/tokio/latest/tokio/task/coop/index.html) and [periodic event service](https://docs.rs/tokio/latest/tokio/runtime/index.html). Telos can apply those scheduling principles without adopting a poll-based callable model.

With a continuously ready producer and a timer, bound turns to the next poll and turns to the timer's execution. Include an always-ready future chain with explicit checkpoints. Contain the no-checkpoint control with a host limit and expect host termination, never a synthetic successful yield.
