---
ticket_code: T0263
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 1
decisions: [D2, D4, D11]
depends_on: [T0260]
---

# Construct typed selector and message failures at their native producers

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D4, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Verify disclosure and reporting](universe.errors.disclosure.md).

## Scope

Remove the native string failure path from Selector.parse and Selector.make. Keep exact selectors, selector patterns, message argument validation and reflective request errors distinguishable.

## Implementation

1. Trace the common decoder into `selector_parse` and `selector_make`. Retain reason and actual offending slot or shape at the point of failure. Keep the position optional until the decoder supplies a verifiable span.
2. Box ordinary success and failure once in the declared Result. Check pattern input, slot order, base/kind mismatches and other invalid shapes against the real grammar. Gate a duplicate-label rejection on the decoder's own rule.
3. Audit Message creation and decoding, including wrong selector/pack shape. Preserve its declared argument failure and record any need for the next wave's richer argument fields. Keep host infrastructure failures on their own path.

## Acceptance criteria

- [ ] Valid selectors round trip identically. Malformed syntax and invalid formation produce distinct typed failures without an uncaught RuntimeError::Message. A pattern used as an exact selector receives an actionable correction.
- [ ] No invented zero offset, label ban or input echo appears in the error. Verified offsets survive a non-ASCII prefix and every unavailable position stays absent.
- [ ] Message rejects an incompatible argument pack using the declared channel. No failed decoder publishes a partial selector or message. Actual host boxing failure remains outside Result.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Run a shared valid/invalid corpus through the common decoder and both guest primitives. Compare offsets, shape, exact error case, privacy and get behavior, then repeat with an imported producer.

## References

- Telos source · [`selector.telos`](../../../plans/universe/errors/source/universe/src/selector.telos) · [`message.telos`](../../../plans/universe/errors/source/universe/src/message.telos) · [`text/errors.telos`](../../../plans/universe/errors/source/universe/src/text/errors.telos) · [`diagnostic/argument.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/argument.telos)
- Telos tests · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Rust reference · [`native.rs · parse_selector`](../../../plans/universe/errors/source/rust/src/native.rs#L54) · [`native.rs · form_selector`](../../../plans/universe/errors/source/rust/src/native.rs#L67) · [`native.rs · FormationFailure`](../../../plans/universe/errors/source/rust/src/native.rs#L62) · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87) · [`runtime.rs · selector_uses_the_exact_decoder_without_echoing_invalid_input`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L55)
- Integration points · [`telos-common/src/selector.rs`](../../../../../telos-common/src/selector.rs) · [`telos-core/src/primitive/selector.rs`](../../../../../telos-core/src/primitive/selector.rs) · [`telos-core/src/primitive/message.rs`](../../../../../telos-core/src/primitive/message.rs) · [`telos-core/src/primitive/selector_pattern.rs`](../../../../../telos-core/src/primitive/selector_pattern.rs) · [`packages/universe/src/selector.telos`](../../../../../packages/universe/src/selector.telos) · [`packages/universe/src/message.telos`](../../../../../packages/universe/src/message.telos)
- Design and evidence · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition) · [evidence and integration boundaries](../../../plans/universe/errors/source/README.md#evidence-and-integration-boundaries)
