# Timers and deadlines

[Design index](../README.md) · 20 · Proposed contract

## Clock and ordering

Use a monotonic clock for elapsed time. Preserve the clock identity on each absolute deadline. The [Universe clock](../../../../../packages/universe/src/time/clock.telos) already restricts comparison to one clock. Reject arithmetic across different clocks before queue insertion. A wall-clock change must not advance an existing relative delay.

Compute the deadline once from a checked duration. Reject negative durations and unrepresentable deadlines through existing argument or range failure rules. Never wrap an overflow into an immediately due timer. A zero-duration sleep is eligible on the next event service, without a blocking host call. It carries no promise about which other task executes first. Use explicit task yield for relinquishment.

The [timer queue](../../../../../telos-core/src/reactor/timer.rs) orders by earliest deadline and then insertion sequence. Preserve that order for equal deadlines. A sequence rollover must not reverse live ties. A heap gives logarithmic insertion and cheap inspection of the next deadline. A scan is simpler for one timer but prices each event check in proportion to all outstanding deadlines.

## Poll loop

Take the earliest live deadline, the driver's requested cutoff and any host poll cap. Wait at most the smallest nonnegative remaining interval. Re-read time after each return. A due timer must never be delayed by a subsequent blocking poll. A short return must never resolve a timer early. A late return may observe several due timers. Service bounded batches and keep the rest eligible.

On revocation retire the token and release the target immediately. A stale heap node may remain until removal if it retains no target, cannot lengthen the wait and does not count as active. Compact when stale storage grows outside an explicit bound. Measure this with repeated long timeouts on immediately completing sources.

## Deadline or result?

[Wait arbitration](../execution/08-waits.md) decides the first observed eligible commit. An already settled source wins the initial check. For simultaneously due timers follow insertion sequence. For independent external sources record actual admission order, without inventing a physical ordering finer than the clock can observe. A timeout removes only its own interest unless the caller has explicit task control.

With a controlled clock test zero, one tick before, exact deadline, one tick after, equal deadlines, cancellation of the earliest entry and a delay spanning several empty polls. Verify no early settlement, one winning callback, stable order and no leftover effective deadline. For the real clock measure lateness separately from time spent ready but unscheduled.
