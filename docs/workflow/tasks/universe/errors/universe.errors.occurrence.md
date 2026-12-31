---
ticket_code: T0247
status: planned
priority: P0
work_unit: T3
gate: G3
decisions: [D1, D7]
depends_on: [T0244]
---

# Capture immutable origin, bounded frames and guest roots before unwind

Planned · P0 · [T3](../../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery) · [G3](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D7](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Run the first structured raise](universe.errors.raise-execution.md).

## Scope

Keep execution history on a VM-owned occurrence while the same immutable error can be raised repeatedly or returned normally.

## Implementation

1. Root the payload and witness before the first safepoint. Keep the precise origin plus any checked extraction caller. Split capture from public materialization of Raised and Traceback.
2. Capture only frames about to be lost, including immediately before cleanup. Append native and fiber boundaries once per crossing. Use activation identity to distinguish recursion from repeated observation.
3. Trace pending values, witnesses, displaced occurrences and continuations through stack, controls, parked fibers and handler transitions. Snapshot only authorized coordinates and labels. Exclude locals and receiver objects.

## Acceptance criteria

- [ ] Raising the same payload twice records distinct sites. A rethrow preserves its original site and trace. Disabled capture produces an explicit reason.
- [ ] Recursive frames sharing a span survive. Repeated misses do not duplicate frames. The 64-frame trial limit has a truncation marker and bounded retention.
- [ ] Forced collection before handler invocation, during a suspended cleanup and after fiber handoff retains every live occurrence and releases it after the final owner drops.

## Verification

Extend `control_phase_root_tracing_covers_all_variants` with parked and displaced histories. Compare visited roots and frame-walk counts for a shallow catch inside a deep unrelated stack. Include a native failure crossing two fibers.

## References

- Telos source · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`concurrency/fiber.telos`](../../../plans/universe/errors/source/universe/src/concurrency/fiber.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`cleanupDisplacesWithoutChangingTheCauseChain`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L107) · [`asynchronousGuestRaisesRetainTheirOriginAfterForwarding`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L179)
- Rust reference · [`control.rs · Raised`](../../../plans/universe/errors/source/rust/src/control.rs#L46) · [`control.rs · Raised::trace_roots`](../../../plans/universe/errors/source/rust/src/control.rs#L182) · [`control.rs · Pending::trace_roots`](../../../plans/universe/errors/source/rust/src/control.rs#L270) · [`runtime.rs · repeated_awaiters_get_private_trace_views`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L158)
- Integration points · [`telos-core/src/vm/control.rs`](../../../../../telos-core/src/vm/control.rs) · [`telos-core/src/vm/gc.rs`](../../../../../telos-core/src/vm/gc.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/api.rs`](../../../../../telos-core/src/vm/api.rs) · [`telos-core/src/diagnostics/traceback.rs`](../../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-core/src/primitive/fiber.rs`](../../../../../telos-core/src/primitive/fiber.rs)
- Design and evidence · [capture and ownership](../../../plans/universe/errors/reporting.md#capture-and-ownership) · [cleanup is an exit rule](../../../plans/universe/errors/handling.md#cleanup-is-an-exit-rule)
