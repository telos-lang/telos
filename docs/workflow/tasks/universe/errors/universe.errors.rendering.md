---
ticket_code: T0257
status: planned
priority: P1
work_unit: T6
gate: G6
decisions: [D4, D5, D7, D10]
depends_on: [T0256]
---

# Share a bounded layout between live formatting and safe host projections

Planned · P1 · [T6](../../../plans/universe/errors/implementation.md#t6-produce-one-diagnostic-per-chosen-sink) · [G6](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D4, D5, D7, D10](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Compose application reports](universe.errors.reports.md).

## Scope

Implement one layout for explicit rendering and uncaught reporting. The host must be able to format during unwind without entering guest code.

## Implementation

1. Separate live witness projection from approved frozen literals, scalar fields and captured text. Provide an opaque public fallback. Preserve the primary failure on guest formatter failure and preserve host termination independently.
2. Normalize causes, context and forwarding links. Select the nearest authored package code, then the outer report hint, nearest local help, safe suggestion and deeper advice in order. Never borrow a primary code or hint from displacement.
3. Implement human, inline and verbose layouts. Escape user controls, close styling, bound traversal and count hidden forwarding hops. Use path-local cycle checks and share authorized projections across branches.

## Acceptance criteria

- [ ] The default view emits one actionable hint. Inline is plain and single-line. Verbose shows ordered frames, displacement and distinct hints. Identical messages on separate real nodes remain separate.
- [ ] The trial limits of 32 visible levels, 8 displaced levels, 64 nodes, 64 frames and 64 KiB cut safely on UTF-8 boundaries. Each cut is marked once. A shared cause remains visible in both branches.
- [ ] Frozen rendering executes zero guest getters. An explicit formatter raise yields a neutral marker. A hard budget or cancellation remains a host outcome.

## Verification

Compare exact strings for nested reports, forwarding, cycles, repeated hints, unavailable traces and a multibyte boundary. Instrument formatter counts. Use `escape_data_before_layout_and_truncate_on_utf8_boundaries` and `formatting_and_sink_faults_have_different_owners` as controls.

## References

- Telos source · [`diagnostic/render.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/render.telos) · [`diagnostic/report.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/report.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Guest fixtures · [`writerReceivesOneDiagnosticAndOneTerminalNewline`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L44) · [`aRetryHintDoesNotStartAnotherRequest`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L131)
- Rust reference · [`render.rs · collect`](../../../plans/universe/errors/source/rust/src/render.rs#L234) · [`render.rs · Diagnostic`](../../../plans/universe/errors/source/rust/src/render.rs#L135) · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179) · [`bridge.rs · live_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L116) · [`runtime.rs · render_stops_cycles_and_reuses_a_projection_for_a_shared_tail`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L225)
- Integration points · [`telos-core/src/diagnostics/traceback.rs`](../../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-core/src/diagnostics/suggest.rs`](../../../../../telos-core/src/diagnostics/suggest.rs) · [`telos-core/src/value/pretty.rs`](../../../../../telos-core/src/value/pretty.rs) · [`telos-core/src/vm/console_intrinsic.rs`](../../../../../telos-core/src/vm/console_intrinsic.rs) · [`packages/universe/src/text/format.telos`](../../../../../packages/universe/src/text/format.telos)
- Design and evidence · [one render pass](../../../plans/universe/errors/reporting.md#one-render-pass) · [safe and ordinary rendering](../../../plans/universe/errors/reporting.md#safe-and-ordinary-rendering)
