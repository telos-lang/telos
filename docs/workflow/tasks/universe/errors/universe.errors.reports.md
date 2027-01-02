---
ticket_code: T0256
status: planned
priority: P1
work_unit: T6
gate: G6
decisions: [D2, D5, D7, D10]
depends_on: [T0252, T0255]
---

# Implement context, help overrides, typed search and occurrence round trips

Planned · P1 · [T6](../../../plans/universe/errors/implementation.md#t6-produce-one-diagnostic-per-chosen-sink) · [G6](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D5, D7, D10](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Diagnose discarded outcomes](../../closed/universe.errors.discard.md) · [Transport recipe evidence](../../closed/universe.errors.recipe-artifacts.md).

## Scope

Implement the application-side Fallible and Report API while preserving the domain value, typed cause chain and any captured occurrence as separate information.

## Implementation

1. Implement persistent frames, idempotent `Report.of`, `Report.fromRaised`, `context` and `withHelp`. Keep the original witness. An outer context becomes the local Display. Repeated wrapping shares the tail.
2. Provide one imported Context extension for Result and Option. Keep `withContext` and `check` lazy, and `bail` an explicit failure constructor. A throwing context callback follows the normal guest path.
3. Start `find` at the original error and `findSource` at the first cause. Use admitted type tests, reference identity for cycles and finite value traversal. Distinguish complete, found, truncated and cyclic searches.

## Acceptance criteria

- [ ] No successful operation evaluates a lazy message. A failure evaluates it once. Ordinary wrapping allocates no traceback and preserves the original typed fields.
- [ ] Raising a report after capturing A creates B. A handler for the inner type misses B. Capturing B retains B as the active occurrence, the original payload and exactly one copy of each context.
- [ ] Search survives more presentation frames than the display budget, follows real forwarding links and ignores displaced errors. Cycles terminate without invoking user equality.

## Verification

Run the lazy-context, cleanup-displacement and domain-search fixtures with handwritten errors first. Assert that `Fallible<T>` is an alias of `Result<T, Report>` through an imported API. Add counters, an inaccessible search target, an equal-but-distinct pair and a cycle. Repeat the two-occurrence round trip through an imported client.

## References

- Telos source · [`diagnostic/report.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/report.telos) · [`diagnostic/search.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/search.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos) · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Guest fixtures · [`contextAndCheckAreLazy`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L73) · [`cleanupDisplacesWithoutChangingTheCauseChain`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L107) · [`deploymentClassifiesTheDomainAndKeepsTheTypedValue`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L254)
- Rust reference · [`control.rs · Raised`](../../../plans/universe/errors/source/rust/src/control.rs#L46) · [`render.rs · Node`](../../../plans/universe/errors/source/rust/src/render.rs#L62) · [`runtime.rs · context_forwarding_and_hint_precedence_match_the_cli_contract`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L185)
- Integration points · [`packages/universe/src/result.telos`](../../../../../packages/universe/src/result.telos) · [`packages/universe/src/option.telos`](../../../../../packages/universe/src/option.telos) · [`telos-semantic/src/checker/expression.rs`](../../../../../telos-semantic/src/checker/expression.rs) · [`telos-core/src/typing/membership.rs`](../../../../../telos-core/src/typing/membership.rs) · [`telos-core/src/vm/control.rs`](../../../../../telos-core/src/vm/control.rs)
- Design and evidence · [Application API](../../../plans/universe/errors/reporting.md#application-api) · [keep the channels visible](../../../plans/universe/errors/handling.md#keep-the-channels-visible)
