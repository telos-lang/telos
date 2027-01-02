# Future composition and timeouts

[Design index](../README.md) · 26 · Proposed contract

## Combinator rules

Register dependencies once. The result has exactly one private completion source. A continuation is eligible only after the matching input state commits. Callback entry can itself suspend. Do not settle the derived result merely because a callback returned control to its driver.

| Operation | Success | Failure or special input |
|---|---|---|
| `map<U>((T) -> U)` | Apply once and store the returned U, even if U is a future | Bypass callback and preserve original failure |
| `then<U>((T) -> Future<U>)` | Apply once and adopt exactly the returned future's outcome | Bypass on input failure. Reject direct self-adoption by identity. |
| `catch((FailureValue) -> T)` | Forward unchanged | Apply once to the error value, then settle with its return or new failure |
| `recoverWith((FailureValue) -> Future<T>)` | Forward unchanged | Apply once and adopt, with the same identity check |
| `flatten` | Adopt one level | Preserve the failing level's identity |
| `all` | Preserve input order and duplicate positions | First observed failure wins and detaches all remaining interests. Empty input succeeds with an empty list. |
| `allSettled` | Preserve positions as result values | An input failure occupies its slot. Empty input succeeds. |
| `race` | First observed settlement wins | Failure can win. An empty list produces the existing argument failure. |
| `timeout` | A ready source wins after argument validation | On expiration reject the derived future, release its timer and detach its input interest |

`FailureValue` is a descriptive placeholder for the [diagnostic owner's type](27-failures.md). The [existing implementations](../../../../../packages/universe/src/concurrency/future.telos#L247) establish compatibility targets. Review differences in failure forwarding before activation. In particular, implementing adoption by invoking `await` can accidentally turn a plain rejection into a captured throw.

## Order and retention

Capture input positions once before publishing callbacks. For inputs ready on registration, subscribe in input order. For later settlements use observed commit order. An inline winner can precede the return of its own subscription. Dispose of that handle on return, skip unneeded registrations and retain the original winner. Keep independent registrations for duplicate input positions. A failed branch cannot resolve twice through the same alias.

Use checked identity for self-adoption. A user equality override must never decide adoption. A longer unresolved cycle with no progress source follows [quiescence](../scheduling/18-progress.md). Do not promise general cycle detection.

A negative timeout fails before creating a timer, including on a ready source. For zero delay, first observe current readiness, then follow [deadline ordering](../scheduling/20-time.md). A losing timeout does not cancel a shared producer. [Backoff](../../../../../packages/universe/src/concurrency/backoff.telos) computes a zero-based delay independently of waiting. Preserve the cap, validate bounds and let cancellation remove only the outstanding delay interest.

## Cost and cases

Ordered aggregation needs storage proportional to input positions and detachable interests. A quick return without detachment can retain entire task trees. Test out-of-order success, callback suspension followed by failure, self-adoption, two already-ready inputs, duplicate positions, timer-first and input-first races, and long losing timers. Measure outstanding targets after each result becomes unreachable.
