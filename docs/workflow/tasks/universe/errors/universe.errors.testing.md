---
ticket_code: T0268
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 3
decisions: [D1, D2, D6, D7, D11]
depends_on: [T0267]
---

# Preserve assertion operands, protocol failures and harness classification

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D6, D7, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate contract checks](universe.errors.contracts.md).

## Scope

Keep assertion failures machine-readable through discovery, execution, classification and event serialization. Distinguish an assertion from a guest raise, a malformed harness request and a failed test-class constructor.

## Implementation

1. Migrate AssertionRaised with site, relation, actual, expected and optional detail message. Preserve operand capture order, lazy rendering, user assertions and the distinction between a returned error and an observed raise.
2. Replace root strings in registration, context, suite, filter, event stream and harness checks with typed protocol failures. Wrap construction failure with its original typed cause where applicable. Preserve selector failures without exposing private registration details.
3. Update expectRaises, equality and event projections for AnyError and occurrence access. Keep AssertionFailure, TestFailure, TestFailed, FailureDetail, TestOutcome and other reporting records as data about a test.

## Acceptance criteria

- [ ] A failing assertion yields its original operands and declaration site before rendering, then one correctly classified event. Passing, skipped, filtered, ordinary raise and returned-error fixtures retain their distinctions.
- [ ] A bad event sequence and a failed class constructor have distinct identities. A nested selector failure remains accessible through its approved cause. Registration visibility and event order hold after import.
- [ ] The existing discovery, filter, event wire, structured capture, origin and user assertion fixtures execute with nonzero test counts. A negative fixture cannot throw a test result record.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Run the affected Universe test modules and a provider/consumer discovery fixture. Compare the event stream, counters, structured operands and final human report to the old-image baseline, including one failing formatter.

## References

- Telos source · [`testing/.telos`](../../../plans/universe/errors/source/universe/src/testing/.telos) · [`testing/assertion.telos`](../../../plans/universe/errors/source/universe/src/testing/assertion.telos) · [`testing/assertions.telos`](../../../plans/universe/errors/source/universe/src/testing/assertions.telos) · [`testing/context.telos`](../../../plans/universe/errors/source/universe/src/testing/context.telos) · [`testing/event.telos`](../../../plans/universe/errors/source/universe/src/testing/event.telos) · [`testing/event-stream.telos`](../../../plans/universe/errors/source/universe/src/testing/event-stream.telos) · [`testing/harness.telos`](../../../plans/universe/errors/source/universe/src/testing/harness.telos) · [`testing/outcome.telos`](../../../plans/universe/errors/source/universe/src/testing/outcome.telos) · [`testing/protocol.telos`](../../../plans/universe/errors/source/universe/src/testing/protocol.telos) · [`testing/registration.telos`](../../../plans/universe/errors/source/universe/src/testing/registration.telos) · [`testing/suite.telos`](../../../plans/universe/errors/source/universe/src/testing/suite.telos)
- Telos tests · [`tests/testing/.telos`](../../../plans/universe/errors/source/universe/tests/testing/.telos) · [`assertions/extended-assertions-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/assertions/extended-assertions-test.telos) · [`assertions/user-assertions-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/assertions/user-assertions-test.telos) · [`events/event-wire-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/events/event-wire-test.telos) · [`harness/filter-selection-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/harness/filter-selection-test.telos) · [`harness/structured-before-render-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/harness/structured-before-render-test.telos) · [`origin/raised-equality-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/origin/raised-equality-test.telos) · [`registration/class-discovery-test.telos`](../../../plans/universe/errors/source/universe/tests/testing/registration/class-discovery-test.telos) · [`support/check.telos`](../../../plans/universe/errors/source/universe/tests/testing/support/check.telos)
- Rust reference · [`control.rs · Raised`](../../../plans/universe/errors/source/rust/src/control.rs#L46) · [`bridge.rs · live_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L116) · [`render.rs · Diagnostic`](../../../plans/universe/errors/source/rust/src/render.rs#L135) · [`runtime.rs · context_forwarding_and_hint_precedence_match_the_cli_contract`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L185)
- Integration points · [`packages/universe/src/testing/assertion.telos`](../../../../../packages/universe/src/testing/assertion.telos) · [`packages/universe/src/testing/harness.telos`](../../../../../packages/universe/src/testing/harness.telos) · [`packages/universe/src/testing/registration.telos`](../../../../../packages/universe/src/testing/registration.telos) · [`packages/universe/src/testing/event-stream.telos`](../../../../../packages/universe/src/testing/event-stream.telos) · [`packages/universe/tests/testing/`](../../../../../packages/universe/tests/testing/) · [`telos-core/src/modules/package_executable.rs`](../../../../../telos-core/src/modules/package_executable.rs) · [`telos-core/src/vm/expectation_observer.rs`](../../../../../telos-core/src/vm/expectation_observer.rs)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [universe tests](../../../plans/universe/errors/inventory.md#universe-tests)
