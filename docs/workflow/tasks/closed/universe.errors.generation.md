---
ticket_code: T0254
status: closed
priority: P1
work_unit: T5
gate: G5
decisions: [D1, D4, D5, D9]
depends_on: [T0253]
---

# Publish complete Display and Error implementations with typed causes

Closed · P1 · [T5](../../plans/universe/errors/implementation.md#t5-generate-ordinary-evidence-and-tooling-metadata) · [G5](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D4, D5, D9](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Bind error recipes](universe.errors.recipes.md).

## Scope

Synthesize normal method bodies and witnesses as one declaration transaction. An incomplete sum cannot provide partial evidence to callers.

## Implementation

1. Collect all declared VariantIds including hidden cases, zero-payload cases and same-base overloads. Reject sum-root recipes and mixed manual and generated Display ownership. Preserve handwritten Display for a bare product recipe.
2. Generate local Display, code, help and cause projections from checked component coordinates. Forwarding delegates presentation while keeping the immediate inner value. Honor explicit Debug and compatible handwritten getters.
3. Check generated-member conflicts and ordinary coherence, reserve unique package codes and commit the full owner once. Remove the contribution when the final annotation disappears. Store conversion requests for separate admission.

## Acceptance criteria

- [x] A missing case, conflicting getter or duplicate package code yields no new witness or partial lookup entry. Conflicts report both source locations. Independent packages can reuse a code.
- [x] A generic wrapper resolves conditional formatter bounds. Absent optional causes stay absent. A forwarding case preserves typed inspection and emits the inner description once.
- [x] Direct, generic and erased sends reach the same generated body. Removing the last recipe invalidates consumers. An explicit implementation still works with no attribute import.

## Verification

Check generated callable, requirement, variant and component IDs in semantic tests. Run the five scenario shapes using explicit mappings until G8. Include the stored-message collision test and a failed edit followed by restoration.

## References

- Telos source · [`diagnostic/attributes.telos`](../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/method_acquisition_error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/method_acquisition_error.telos)
- Telos tests · [`errors/scenarios.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Guest fixtures · [`binaryFailureHasCoordinates`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L66) · [`aRetryHintDoesNotStartAnotherRequest`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L131) · [`forwardedPaymentStopsLaterWork`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L192)
- Rust reference · [`recipe.rs · Package`](../../plans/universe/errors/source/rust/src/recipe.rs#L335) · [`recipe.rs · DisplayPlan`](../../plans/universe/errors/source/rust/src/recipe.rs#L91) · [`bridge.rs · live_node`](../../plans/universe/errors/source/rust/src/bridge.rs#L116) · [`recipes.rs · atomic_publication_checks_completeness_uniqueness_and_removal`](../../plans/universe/errors/source/rust/tests/recipes.rs#L138)
- Integration points · [`telos-semantic/src/attribute_publication.rs`](../../../../telos-semantic/src/attribute_publication.rs) · [`telos-semantic/src/attribute_staging.rs`](../../../../telos-semantic/src/attribute_staging.rs) · [`telos-semantic/src/attribute_analysis.rs`](../../../../telos-semantic/src/attribute_analysis.rs) · [`telos-core/src/compiler/attribute_plan.rs`](../../../../telos-core/src/compiler/attribute_plan.rs) · [`telos-core/src/compiler/attributes.rs`](../../../../telos-core/src/compiler/attributes.rs)
- Design and evidence · [one annotation family](../../plans/universe/errors/declarations.md#one-annotation-family) · [conversions are a separate promise](../../plans/universe/errors/declarations.md#conversions-are-a-separate-promise)

## Acceptance review

The [semantic checks](../../../../telos-semantic/tests/semantic/capabilities/error_recipes.rs)
bind exact cases and component references, inspect the selected methods
and reject incomplete sums, stored-message conflicts, duplicate codes and
unproved obligations without publishing a partial owner. The provider
and consumer independently use `E_WIRE`.

The [runtime regressions](../../../../telos-core/tests/core/language/error_recipes.rs)
check generated and handwritten conditional implementations, immediate
typed causes, optional absence, explicit Display and Debug, manual
`mapErr` and removal followed by restoration. The handwritten control
imports no recipe attribute. The [dispatch amendment and receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#conditional-implementation-and-default-environments)
record the separation of implementation and trait-default evidence.
Conversion requests remain inert until G8.
