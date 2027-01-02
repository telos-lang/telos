---
ticket_code: T0247
status: closed
priority: P0
work_unit: T3
gate: G3
decisions: [D1, D7]
depends_on: [T0244]
---

# Capture immutable origin, bounded frames and guest roots before unwind

Closed · P0 · [T3](../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery) · [G3](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Run the first structured raise](universe.errors.raise-execution.md).

## Scope

Keep execution history on a VM-owned occurrence while the same immutable error can be raised repeatedly or returned normally.

## Implementation

1. Root the payload and witness before the first safepoint. Keep the precise origin plus any checked extraction caller. Split capture from public materialization of Raised and Traceback.
2. Capture only frames about to be lost, including immediately before cleanup. Append native and fiber boundaries once per crossing. Use activation identity to distinguish recursion from repeated observation.
3. Trace pending values, witnesses, displaced occurrences and continuations through stack, controls, parked fibers and handler transitions. Snapshot only authorized coordinates and labels. Exclude locals and receiver objects.

## Acceptance criteria

- [x] Raising the same payload twice records distinct sites. A rethrow preserves its original site and trace. Disabled capture produces an explicit reason.
- [x] Recursive frames sharing a span survive. Repeated misses do not duplicate frames. The 64-frame trial limit has a truncation marker and bounded retention.
- [x] Forced collection before handler invocation, during a suspended cleanup and after fiber handoff retains every live occurrence and releases it after the final owner drops.

## Implementation in the consolidation candidate

A fresh raise has a distinct producer. Handler search, suspended cleanup and
terminal fiber exit capture before destructive unwind. The VM retains the
innermost 64 records and a separate origin. Forced collection covers saved
transfers, parked handlers and the final consumer. `control_phase_root_tracing_covers_all_variants`
now verifies live heap edges across `OnBody`, `OnMatch`, `OnHandler`, and
`EnsureCleanup` (displaced raise and non-local return), and
`occurrence_identity_belongs_to_an_unwind_not_a_payload_or_span` asserts
disabled-capture human/JSON output (`[trace capture disabled]` /
`"traceUnavailable":"trace capture disabled"`).

A two-argument handler and `Raised.current` observe the same producer.
The typed-handler fixture rethrows it through a group
and catches it by concrete type after forced collection. The identity
fixture compares source offsets, preserved frames and nested restoration.

See the [DIAG001.C1.P2 evidence](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#debug-verification-for-the-cutover).

## Verification

Strict private Universe SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31` on the debug pair.
Native surface check passed for 607 declarations. The parser passed 3/3,
semantic existential checks 28/28 and selected core library tests 36/36.
Errors passed 21/21 positive and 13/13 negative cases. Concurrency passed
147/147 positive and 19/19 negative cases. Both source-denied tests passed
(2/2), as did the CLI traceback check (1/1 with `CARGO_INCREMENTAL=0`).

Extend `control_phase_root_tracing_covers_all_variants` with parked and displaced histories. Compare visited roots and frame-walk counts for a shallow catch inside a deep unrelated stack. Include a native failure crossing two fibers.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`concurrency/fiber.telos`](../../plans/universe/errors/source/universe/src/concurrency/fiber.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`cleanupDisplacesWithoutChangingTheCauseChain`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L107) · [`asynchronousGuestRaisesRetainTheirOriginAfterForwarding`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L179)
- Rust reference · [`control.rs · Raised`](../../plans/universe/errors/source/rust/src/control.rs#L46) · [`control.rs · Raised::trace_roots`](../../plans/universe/errors/source/rust/src/control.rs#L182) · [`control.rs · Pending::trace_roots`](../../plans/universe/errors/source/rust/src/control.rs#L270) · [`runtime.rs · repeated_awaiters_get_private_trace_views`](../../plans/universe/errors/source/rust/tests/runtime.rs#L158)
- Integration points · [`telos-core/src/vm/control.rs`](../../../../telos-core/src/vm/control.rs) · [`telos-core/src/vm/gc.rs`](../../../../telos-core/src/vm/gc.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/api.rs`](../../../../telos-core/src/vm/api.rs) · [`telos-core/src/diagnostics/traceback.rs`](../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-core/src/primitive/fiber.rs`](../../../../telos-core/src/primitive/fiber.rs)
- Design and evidence · [capture and ownership](../../plans/universe/errors/reporting.md#capture-and-ownership) · [cleanup is an exit rule](../../plans/universe/errors/handling.md#cleanup-is-an-exit-rule)

## Acceptance evidence

The focused control tests compare a two-frame suffix over 96
activations with a capped full capture, repeated misses, disabled capture,
and collection through parking and final release. The original capture and
handoff receipts remain applicable to this VM implementation.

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
