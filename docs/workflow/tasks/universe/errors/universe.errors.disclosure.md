---
ticket_code: T0260
status: planned
priority: P1
work_unit: T6
gate: G6
decisions: [D4, D5, D7, D9, D10]
depends_on: [T0258, T0259]
---

# Prove secret handling, source permissions and cross-sink failure behavior

Planned · P1 · [T6](../../../plans/universe/errors/implementation.md#t6-produce-one-diagnostic-per-chosen-sink) · [G6](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D4, D5, D7, D9, D10](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Connect console and host sinks](universe.errors.console.md) · [Integrate editor assistance](universe.errors.assistance.md).

## Scope

Close the reporting gate with adversarial fixtures that distinguish approved public presentation from accidental disclosure. Exercise both direct and source-denied clients.

## Implementation

1. Create synthetic, unique sentinels for a stored token, a private selector and an inaccessible source excerpt. Include one custom Debug implementation and one opaque value.
2. Exercise direct, nested, generic, existential and Dynamic values through Debug, pretty formatting, dbg, Display, report sinks, host rendering, JSON and editor views. Check whole buffers including labels and suggestions.
3. Force failures in Display, Debug, cause traversal and the writer. Confirm a safe fallback and compare the actual renderer invocation count during unwinding.

## Acceptance criteria

- [ ] No sentinel appears in any captured channel, source label, suggestion or public metadata. A permitted spelling suggestion is still available to an authorized caller.
- [ ] Explicit Debug wins over structural and dynamic fallback. Verbose output alone grants no source or payload access. Unauthorized source is absent even when requested.
- [ ] Each failing projection preserves the primary condition or the original terminal policy. A broken writer receives no recursive diagnostic. All five [scenario shapes](../../../plans/universe/errors/examples.md) have presentation checks before family migration.

## Verification

Archive the redaction matrix with destination, viewer, options, captured bytes and expected safe text. Use fixture-local providers for domains that land in G7. Re-run one visibility edit incrementally and compare to cold analysis.

## References

- Telos source · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/render.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/render.telos)
- Telos tests · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos) · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`groupHandlerAcceptsDataAndClassErrors`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L327)
- Rust reference · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179) · [`render.rs · Fault`](../../../plans/universe/errors/source/rust/src/render.rs#L86) · [`runtime.rs · formatting_and_sink_faults_have_different_owners`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L264)
- Integration points · [`telos-core/src/value/pretty.rs`](../../../../../telos-core/src/value/pretty.rs) · [`telos-core/src/vm/console_intrinsic.rs`](../../../../../telos-core/src/vm/console_intrinsic.rs) · [`telos-core/src/diagnostics/suggest.rs`](../../../../../telos-core/src/diagnostics/suggest.rs) · [`telos-core/src/diagnostics/traceback.rs`](../../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-core/tests/language_corpus/output.rs`](../../../../../telos-core/tests/language_corpus/output.rs) · [`telos-cli/tests/dev/traceback.rs`](../../../../../telos-cli/tests/dev/traceback.rs)
- Design and evidence · [safe and ordinary rendering](../../../plans/universe/errors/reporting.md#safe-and-ordinary-rendering) · [output and assistance](../../../plans/universe/errors/verification.md#output-and-assistance) · [Plugin class and redaction](../../../plans/universe/errors/examples.md#5-redacted-debug-a-plugin-class-and-two-ways-to-handle-a-raise)
