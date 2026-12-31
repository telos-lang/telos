---
ticket_code: T0274
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 5
decisions: [D6, D7, D11]
depends_on: [T0269, T0270, T0271, T0272]
---

# Classify fiber lifecycle, deadlock, self-adoption and timeout failures

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D6, D7, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Classify numeric failures](universe.errors.numeric.md) · [Migrate time and random guards](universe.errors.domain-guards.md) · [Separate resource limits](universe.errors.limits.md) · [Classify dynamic boundaries](universe.errors.dynamic.md).

## Scope

Replace residual scheduler strings and the native yield and timeout classes with witnessed conditions while preserving the failure transport established at the asynchronous bridge.

## Implementation

1. Classify native-boundary yield, dead target and invalid lifecycle separately at resume, yield and wakeup. Record a native selector only when it is known. Review remaining NotAllowed and Message sites for reachable misuse versus corrupt scheduler state.
2. Construct FutureError for an empty scheduler with pending work and for self-adoption. Keep inconsistent internal settlement on its proven owner. Populate Timeout from the winning duration and operation at scheduling.
3. Exercise completion, rejection, captured throw, callback failure, cancellation and multiple awaiters. Keep Fiber.error, Fiber.raised, tracer callbacks and the public outcome consistent without replacing a stored occurrence.

## Acceptance criteria

- [ ] Yield across a native boundary, a dead frame and an invalid root operation have distinct outcomes. A fiber returning an error value succeeds and a fiber aborting with that value follows the failure path.
- [ ] Deadlock and self-adoption are distinguishable. Deterministic completion-first and timeout-first trials settle once, preserve the winning duration when relevant and ignore late completion.
- [ ] Each awaiter sees its own boundary and the original throw site for a captured occurrence after collection. An ordinary rejection begins a new occurrence. A host stop remains terminal.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Use deterministic scheduling, a native callback and two waiting fibers. Capture trace and callback counts before and after suspension and forced collection. Reconcile the remaining scheduler dispositions.

## References

- Telos source · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/runtime.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/runtime.telos) · [`diagnostic/tracer.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/tracer.telos) · [`concurrency/fiber.telos`](../../../plans/universe/errors/source/universe/src/concurrency/fiber.telos) · [`concurrency/future.telos`](../../../plans/universe/errors/source/universe/src/concurrency/future.telos) · [`concurrency/completion_source.telos`](../../../plans/universe/errors/source/universe/src/concurrency/completion_source.telos) · [`time/duration.telos`](../../../plans/universe/errors/source/universe/src/time/duration.telos)
- Guest fixtures · [`repeatedAwaitsRetainOneOriginalFailure`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L119) · [`asynchronousGuestRaisesRetainTheirOriginAfterForwarding`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L179)
- Rust reference · [`control.rs · crossing`](../../../plans/universe/errors/source/rust/src/control.rs#L126) · [`control.rs · Raised::trace_roots`](../../../plans/universe/errors/source/rust/src/control.rs#L182) · [`control.rs · Pending::trace_roots`](../../../plans/universe/errors/source/rust/src/control.rs#L270) · [`control.rs · rethrow`](../../../plans/universe/errors/source/rust/src/control.rs#L120) · [`runtime.rs · repeated_awaiters_get_private_trace_views`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L158)
- Integration points · [`telos-core/src/primitive/fiber.rs`](../../../../../telos-core/src/primitive/fiber.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/control.rs`](../../../../../telos-core/src/vm/control.rs) · [`telos-core/src/vm/gc.rs`](../../../../../telos-core/src/vm/gc.rs) · [`packages/universe/src/concurrency/fiber.telos`](../../../../../packages/universe/src/concurrency/fiber.telos) · [`packages/universe/src/concurrency/future.telos`](../../../../../packages/universe/src/concurrency/future.telos) · [`packages/universe/src/concurrency/completion_source.telos`](../../../../../packages/universe/src/concurrency/completion_source.telos)
- Design and evidence · [async handoff](../../../plans/universe/errors/handling.md#async-handoff) · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition)
