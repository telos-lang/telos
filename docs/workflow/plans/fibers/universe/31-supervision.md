# Supervision and detached work

[Design index](../README.md) · 31 · Proposed contract

## Failure owners

A child belongs to exactly one scope or explicit supervisor. Observing a task result does not transfer responsibility for siblings. A manually consumed coroutine already has a caller. Route its stop through that relationship. Do not simultaneously report it as detached scheduler work.

| Policy | On an uncaught child failure | What the owner receives |
|---|---|---|
| Default fail-fast scope | Record the first observed failure, close admission, request cancellation of remaining children and drain cleanup | Primary occurrence with separately retained secondary failures |
| Collecting scope | Keep independent siblings eligible until normal closing or parent cancellation | Ordered outcome per child, including failed and cancelled entries |
| Explicit service supervisor | Consume the failure under a declared policy and continue servicing other work as permitted | Durable observation or a new supervised action |

A child that raises before being joined still fails its default scope. A body that needs recoverable child errors can select the collecting policy, or the child can return a typed domain result. A later join of a previously recorded failure must not restart cancellation or append a duplicate error.

## Ordering

If the body itself fails independently, make that occurrence primary at the call boundary. Keep the earlier child failure as secondary. If the body simply rethrows the same child's occurrence, preserve the shared origin and deduplicate by occurrence identity. Cancellation induced by scope shutdown cannot obscure the initiating fault. Order additional actual failures by observed terminal sequence. Retain a separate trace for each failure.

Detached work requires a named owner whose lifetime extends beyond the local scope. Record a failure before dropping the last child root. Report each unconsumed failure once at its defined service or shutdown boundary. An observer callback that fails owns a new occurrence. A reporter failure must not erase the original or recursively schedule unbounded reporters.

The [VM failure cursor](../../../../../telos-core/src/vm/mod.rs#L738) and [observer failure test](../../../../../telos-core/src/vm/dispatch.rs#L9389) provide compatibility evidence. A new owner cannot silently swallow failures previously visible to an embedding application.

## Restart and cost

A supervisor may launch a fresh task from a retained factory after cleanup. Give it a fresh identity, cap retries and apply [backoff](26-composition.md). Never reenter a failed continuation. Require a producer to opt in because repeating side effects may be unsafe.

Fail-fast reduces wasted work at the cost of reporting several related failures. Collecting increases retention. Exercise simultaneous body and child failure, a joiner rethrow, observer failure, unretrieved detached failure and shutdown during retry delay. Assert primary identity, secondary order, one report and no restart after closure.
