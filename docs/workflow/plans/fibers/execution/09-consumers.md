# Coroutine consumers and executor turns

[Design index](../README.md) · 09 · Proposed contract

## Two destinations for control

A manual consumer issued a particular `call` or `try` and expects a user-visible stop. A driver runs the fiber until the next event that requires a scheduling decision. One manual call may span many driver turns. Preserve both destinations independently.

The [current interleaving fixture](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_coroutine_await_yield_interleaving.telos) supplies the example. Each row identifies one turn. Several turns can belong to one call.

| Turn | Computation | What the original caller receives |
|---|---|---|
| 1 | Child starts and yields `"yield-1"` | The first call returns that string |
| 2 | Caller enters again. Child awaits a pending future | The second call remains open |
| 3 | A scheduled action settles the future with 99 | Nothing yet |
| 4 | Driver reenters the child, which reads 99 and yields `"yield-2"` | The second call returns that string |
| 5 | Third call resumes the child. It returns `"done"` | Terminal value, with `isDone` true |

A pending wait must preserve caller identity, mode, call site and destination. When a child parks, pass its wait to the enclosing executor. Park any suspended parent turns until a user stop belongs to them. The driver may run unrelated work meanwhile. A direct child failure reaches the original call site even after a wake. A protected call observes the failure through its current capture convention. Neither path treats yielding an error value as raising it.

## Compatibility rules

- Keep the first call's argument binding separate from later delivery to the suspended yield expression. Validate the initial callable shape before consuming its first turn.
- A user yield consumes only the current consumer link. A later valid manual caller may establish a new link. A wait suspension preserves the link.
- A scheduler cannot adopt a yielded manual fiber or invent an operand. A scheduled task without a consumer cannot execute `Fiber.yield(value)`. Use [task yield](../scheduling/22-fairness.md) for relinquishing execution.
- Reject direct entry into an ancestor blocked on a child. Keep root identity independent of the current consumer.
- Preserve the existing implicit no-value convention of legacy `Fiber.call` and `Fiber.yield`. The new low-level `Unit` contract does not change those operands.

A separate consumer link costs one edge per active call. It prevents accidental task completion on a wait. Prefer a direct blocked-child relation for walking a live chain if the current [heap search](../../../../../telos-core/src/vm/mod.rs#L887) proves expensive. Maintain both ends as one transition and trace them during collection.

Test a three-level chain with different call modes, two pending waits and a failure after the second. Verify the exact caller, error identity and number of completed turns. Repeat with [a scheduled yield](../../../../../telos-core/tests/fixtures/language/concurrency/concurrency_scheduled_yield_has_no_consumer.telos).
