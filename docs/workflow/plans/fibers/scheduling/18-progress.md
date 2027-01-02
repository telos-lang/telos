# When the runtime can still progress

[Design index](../README.md) · 18 · Proposed contract

## Decision procedure

An idle poll reports what happened during one attempt. Quiescence answers whether the driver has any remaining source of progress for its outstanding work. Keep the predicates separate.

Apply the following order at a coherent decision point, after committing the current transition. Host termination remains outside guest recovery.

| Observation | Required action |
|---|---|
| The requested result has settled | Deliver it, even if the executor owns unrelated timers |
| Delivery pending and this decision has not used its event budget | Service one bounded batch, recheck the target and allow ready work to run before another batch |
| Admitted runnable available | Select a turn according to the active policy and [fairness bounds](22-fairness.md) |
| No runnable, but more immediate deliveries remain | Continue with a new event budget, or return pending at the caller's nonblocking limit |
| No runnable, but a live external interest or future deadline exists | Return pending to a nonblocking caller, otherwise wait with a finite wake strategy |
| Driver has finished all required obligations | Complete the drive |
| Outstanding wait, no runnable or eligible progress source | Report quiescence with outstanding wait identities |

A target with no observer does not itself create a source. A pending future, parked stack, stale timer entry, cancelled registration, retained subscription or empty mailbox cannot justify blocking on its own. Count an external producer only while its registration can still deliver. Work supplied by an embedding application requires an explicit wakeable source or a nonblocking drive.

## Transition to sleep

Service pending events and re-evaluate active registrations and the nearest deadline. Arm the wake mechanism before the final availability check. If the check reveals work, skip the wait. A wake delivered after the check must interrupt the wait or remain recorded for the immediate drain. After an early return, empty batch, disconnected source or expired cap, recompute all predicates. Distinguish an interrupted poll from persistent backend failure. Report persistent failure to the owner once and stop polling that failed source.

A conservative executor may wait while an unrelated external producer exists. Without a proven dependency graph it cannot conclude that the producer is irrelevant. Expose the wait set and allow an explicit caller deadline. Never claim a proven cycle from an empty queue.

## Root behavior

A pending root await drives `runUntil(target)`. An already failed target raises at the normal observation boundary. On quiescence fail the drive without settling or corrupting a future that an external owner could later complete. Preserve a manually blocked chain for correct propagation and cleanup. A driver with no outstanding work may return normally.

The extra checks cost queue and registration reads at boundaries. In exchange an arbitrary host poll cap stops influencing guest semantics. [The timer reproduction](../foundation/02-timer-reproduction.md) must pass. Also test an externally settled target with zero runnable fibers, a queued unrelated task that continually replaces itself, a stale queue entry, the last producer being cancelled and a wake exactly between the final check and sleep.
