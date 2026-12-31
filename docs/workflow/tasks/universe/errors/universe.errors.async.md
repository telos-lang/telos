---
ticket_code: T0251
status: planned
priority: P0
work_unit: T4
gate: G4
decisions: [D2, D6, D7, D11]
depends_on: [T0250]
---

# Carry one failure through fibers, futures, callbacks and await

Planned · P0 · [T4](../../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries) · [G4](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D6, D7, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Type the capture bridges](universe.errors.capture.md).

## Scope

Give each future one settle-once state. Keep an explicit rejection distinct from a captured guest raise through forwarding, recovery and suspension.

## Implementation

1. Represent failure as a rejected value or a thrown occurrence. Project `Fiber.error`, `Future.outcome` and `allSettled` from that state, with AnyError for heterogeneous values. Record raised state before terminal frame loss.
2. Route map, then, catch, recoverWith, all, race, timeout and failure observation through the single transition. Keep registrations detachable and preserve the winner under callback reentry.
3. Rethrow captured failures with a private await boundary per observer. Raise a plain rejection at await. Preserve callback replacement failures and scheduler cancellation policy.

## Acceptance criteria

- [ ] Two observers of a thrown failure see the same first site without mutating each other's traces. Reading an outcome never creates a raise. Plain rejection has no preexisting origin.
- [ ] Success, recovery and forwarded rejection each invoke only their applicable callbacks. All-settled preserves input order. An observer failure has its own origin.
- [ ] Late completion, timeout races, self-adoption, cancellation and a parked wait under collection retain one winner and release the losing subscriptions.

## Verification

Run `repeatedAwaitsRetainOneOriginalFailure` and `asynchronousGuestRaisesRetainTheirOriginAfterForwarding` with deterministic scheduling. Add suspension and callback cases under the concurrency corpus and compare direct and imported Future surfaces.

## References

- Telos source · [`concurrency/future.telos`](../../../plans/universe/errors/source/universe/src/concurrency/future.telos) · [`concurrency/completion_source.telos`](../../../plans/universe/errors/source/universe/src/concurrency/completion_source.telos) · [`concurrency/fiber.telos`](../../../plans/universe/errors/source/universe/src/concurrency/fiber.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`repeatedAwaitsRetainOneOriginalFailure`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L119) · [`asynchronousGuestRaisesRetainTheirOriginAfterForwarding`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L179)
- Rust reference · [`control.rs · crossing`](../../../plans/universe/errors/source/rust/src/control.rs#L126) · [`control.rs · Raised::trace_roots`](../../../plans/universe/errors/source/rust/src/control.rs#L182) · [`control.rs · Pending::trace_roots`](../../../plans/universe/errors/source/rust/src/control.rs#L270) · [`runtime.rs · repeated_awaiters_get_private_trace_views`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L158)
- Integration points · [`packages/universe/src/concurrency/future.telos`](../../../../../packages/universe/src/concurrency/future.telos) · [`packages/universe/src/concurrency/completion_source.telos`](../../../../../packages/universe/src/concurrency/completion_source.telos) · [`packages/universe/src/concurrency/fiber.telos`](../../../../../packages/universe/src/concurrency/fiber.telos) · [`telos-core/src/primitive/fiber.rs`](../../../../../telos-core/src/primitive/fiber.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/gc.rs`](../../../../../telos-core/src/vm/gc.rs)
- Design and evidence · [async handoff](../../../plans/universe/errors/handling.md#async-handoff) · [capture and ownership](../../../plans/universe/errors/reporting.md#capture-and-ownership)
