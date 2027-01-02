---
ticket_code: T0251
status: closed
priority: P0
work_unit: T4
gate: G4
decisions: [D2, D6, D7, D11]
depends_on: [T0250]
---

# Carry one failure through fibers, futures, callbacks and await

Closed · P0 · [T4](../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries) · [G4](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D6, D7, D11](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Type the capture bridges](universe.errors.capture.md).

## Scope

Give each future one settle-once state. Keep an explicit rejection distinct from a captured guest raise through forwarding, recovery and suspension.

## Implementation

1. Represent failure as a rejected value or a thrown occurrence. Project `Fiber.error`, `Future.outcome` and `allSettled` from that state, with AnyError for heterogeneous values. Record raised state before terminal frame loss.
2. Route map, then, catch, recoverWith, all, race, timeout and failure observation through the single transition. Keep registrations detachable and preserve the winner under callback reentry.
3. Rethrow captured failures with a private await boundary per observer. Raise a plain rejection at await. Preserve callback replacement failures and scheduler cancellation policy.

## Acceptance criteria

- [x] Two observers of a thrown failure see the same first site without mutating each other's traces. Reading an outcome never creates a raise. Plain rejection has no preexisting origin.
- [x] Success, recovery and forwarded rejection each invoke only their applicable callbacks. All-settled preserves input order. An observer failure has its own origin.
- [x] Late completion, timeout races, self-adoption, cancellation and a parked wait under collection retain one winner and release the losing subscriptions.

## Implementation in the consolidation candidate

Future, FutureView, task and supervisor observations preserve producer
identity. Adoption, timeout, failure observation, recovery and aggregate
settlement use one publication transition. An explicit rejection stays
value-only. `concurrency/occurrence_async_winners.telos` verifies late
completion, source-wins and timeout-wins races (with timer retirement),
self-adoption rejection in `then` and `recoverWith`, and cancellation of a
parked wait under GC. Heterogeneous observations and callbacks now carry
AnyError. The structured failure fixture checks a MessageError through
explicit rejection, independent awaits, Fiber.error and ordered
allSettled results. It also checks the witnessed class adapter. The
terminal fiber result remains the raw value used by Fiber.try.

See the [DIAG001.C1.P2 evidence](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#debug-verification-for-the-cutover).

## Verification

Strict private Universe SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31` on the debug pair.
Native surface check passed for 607 declarations. The parser passed 3/3,
semantic existential checks 28/28 and selected core library tests 36/36.
Errors passed 21/21 positive and 13/13 negative cases. Concurrency passed
147/147 positive and 19/19 negative cases. Both source-denied tests passed
(2/2), as did the CLI traceback check (1/1 with `CARGO_INCREMENTAL=0`).

Run `repeatedAwaitsRetainOneOriginalFailure` and `asynchronousGuestRaisesRetainTheirOriginAfterForwarding` with deterministic scheduling. Add suspension and callback cases under the concurrency corpus and compare direct and imported Future surfaces.

## References

- Telos source · [`concurrency/future.telos`](../../plans/universe/errors/source/universe/src/concurrency/future.telos) · [`concurrency/completion_source.telos`](../../plans/universe/errors/source/universe/src/concurrency/completion_source.telos) · [`concurrency/fiber.telos`](../../plans/universe/errors/source/universe/src/concurrency/fiber.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`repeatedAwaitsRetainOneOriginalFailure`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L119) · [`asynchronousGuestRaisesRetainTheirOriginAfterForwarding`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L179)
- Rust reference · [`control.rs · crossing`](../../plans/universe/errors/source/rust/src/control.rs#L126) · [`control.rs · Raised::trace_roots`](../../plans/universe/errors/source/rust/src/control.rs#L182) · [`control.rs · Pending::trace_roots`](../../plans/universe/errors/source/rust/src/control.rs#L270) · [`runtime.rs · repeated_awaiters_get_private_trace_views`](../../plans/universe/errors/source/rust/tests/runtime.rs#L158)
- Integration points · [`packages/universe/src/concurrency/future.telos`](../../../../packages/universe/src/concurrency/future.telos) · [`packages/universe/src/concurrency/completion_source.telos`](../../../../packages/universe/src/concurrency/completion_source.telos) · [`packages/universe/src/concurrency/fiber.telos`](../../../../packages/universe/src/concurrency/fiber.telos) · [`telos-core/src/primitive/fiber.rs`](../../../../telos-core/src/primitive/fiber.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/gc.rs`](../../../../telos-core/src/vm/gc.rs)
- Design and evidence · [async handoff](../../plans/universe/errors/handling.md#async-handoff) · [capture and ownership](../../plans/universe/errors/reporting.md#capture-and-ownership)

## Acceptance evidence

The concurrency suite covers observation and winner selection.
The source-denied provider and CLI traceback checks cover transport after
suspension and the separate observer boundary. Public release still depends
on the coordinated gate.

See the [acceptance review](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#acceptance-review) for the selected tests and private image.

### Current private debug verification

Debug CLI and strict private Universe at
`ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.
The 50 library tests and 33 core integration tests passed. The focused
proxy and source-denied package selection passed 2/2, with the legacy
proxy also in the 33. The errors corpus passed 23 positive and 16
negative cases. Concurrency passed 147 positive and 19 negative cases.
Both CLI traceback tests and the provider visibility test passed with
`CARGO_INCREMENTAL=0`.
See the [final receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#final-coordinated-verification)
for the build, earlier failures and exact test selections.
