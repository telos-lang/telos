---
ticket_code: T0278
status: planned
priority: P2
work_unit: T8
gate: G8
decisions: [D1, D2, D4, D5, D8]
depends_on: [T0252, T0255]
---

# Select coherent destination-owned FromError witnesses across packages

Planned · P2 · [T8](../../../plans/universe/errors/implementation.md#t8-postfix-propagation-and-checked-conversion) · [G8](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D4, D5, D8](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Diagnose discarded outcomes](../../closed/universe.errors.discard.md) · [Transport recipe evidence](../../closed/universe.errors.recipe-artifacts.md).

## Scope

Prove explicit destination-owned FromError implementations and opted-in construction before enabling propagation syntax. Preserve handwritten mapErr as the route for ambiguous or context-dependent wrapping.

## Implementation

1. Register the ordinary class-side requirement Self.fromError(_ source: S) -> Self with Error evidence on both types. Verify that one destination can publish two disjoint applied conformances without a second registry. Stop for an owner decision if the representation cannot distinguish them.
2. Normalize aliases and substitute applied generic arguments before testing coherence. Generate a conversion only on explicit consent with a unique required source and no additional required context. Keep cause selection independent. Report overlap at both declarations and publish nothing partial.
3. Record the applied proof and callable in checked bodies and artifacts. Select identity, witnessed AnyError packing, Report.of and then a single direct conversion in that order. Preserve ordinary effects of an explicit conversion call.

## Acceptance criteria

- [ ] Handwritten and generated calls construct identical payloads in source and after import. Distinct sources on the same destination resolve unambiguously. A matching method name alone supplies no conformance.
- [ ] Alias overlap, possible generic overlap, optional sources, extra required fields, unrelated destinations and two-hop routes fail with the relevant locations and an explicit mapping suggestion. Changing conversion consent alone invalidates dependent calls and assistance.
- [ ] Identity preserves an unrestricted matching error type. Built-in packing and reporting require the right evidence. No implicit conversion appears at throw or ordinary argument passing, and manual mapErr remains usable with the feature off.

## Verification

Keep the checkout example as the manual control. Add a second fixture that invokes `fromError` directly. Compare two valid sources, an ambiguous source and a context-bearing wrapper. Recheck after alias and visibility edits and with a source-denied provider. Keep public feature enablement gated on the propagation ticket.

## References

- Telos source · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/attributes.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`diagnostic/report.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/report.telos) · [`result.telos`](../../../plans/universe/errors/source/universe/src/result.telos)
- Telos tests · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Guest fixtures · [`forwardedPaymentStopsLaterWork`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L192)
- Rust reference · [`recipe.rs · Semantics`](../../../plans/universe/errors/source/rust/src/recipe.rs#L42) · [`recipe.rs · Package`](../../../plans/universe/errors/source/rust/src/recipe.rs#L335) · [`flow.rs · Conversion`](../../../plans/universe/errors/source/rust/src/flow.rs#L93) · [`flow.rs · propagation`](../../../plans/universe/errors/source/rust/src/flow.rs#L113) · [`assist.rs · remaining_labels`](../../../plans/universe/errors/source/rust/src/assist.rs#L82) · [`recipes.rs · optional_causes_and_explicit_conversion_are_different`](../../../plans/universe/errors/source/rust/tests/recipes.rs#L118)
- Integration points · [`telos-semantic/src/impls.rs`](../../../../../telos-semantic/src/impls.rs) · [`telos-semantic/src/checker/call.rs`](../../../../../telos-semantic/src/checker/call.rs) · [`telos-semantic/src/checker/existential_coercion.rs`](../../../../../telos-semantic/src/checker/existential_coercion.rs) · [`telos-semantic/src/artifact/`](../../../../../telos-semantic/src/artifact/) · [`telos-core/src/compiler/lib/impl_decl.rs`](../../../../../telos-core/src/compiler/lib/impl_decl.rs) · [`telos-core/tests/core/modules/attribute_artifact_equivalence.rs`](../../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs)
- Design and evidence · [conversions are a separate promise](../../../plans/universe/errors/declarations.md#conversions-are-a-separate-promise) · [propagation without unwinding](../../../plans/universe/errors/handling.md#propagation-without-unwinding) · [Checkout conversions](../../../plans/universe/errors/examples.md#3-convert-when-unambiguous-wrap-explicitly-otherwise)
