---
ticket_code: T0261
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 1
decisions: [D1, D4, D6, D11]
depends_on: [T0260]
---

# Promote the existing structured runtime and reflection errors

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D4, D6, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Verify disclosure and reporting](universe.errors.disclosure.md).

## Scope

Finish the handwritten TypeError experiment and give the four other existing data errors a single checked Display and Error implementation. Keep classification records, reflection answers and bilateral operator control signals outside the trait.

## Implementation

1. Compare each declaration, initializer and projection with the producer. Preserve normalized descriptors at argument, assignment, result, field, cast and boundary checks. Carry the declaring holder into Unimplemented.
2. Keep both Unsupported cases with their operands or member, and classify public refusal only after the bilateral dispatch protocol finishes. Keep the internal decline private.
3. Return the six method acquisition cases and internal UriSyntaxError from their Result boundaries. Retain real location evidence when present. Withhold ParseFailure membership if a mandatory position is unavailable.

## Acceptance criteria

- [ ] Each TypeCheckSite round trips through a root catch with the original descriptors. A site alone fails the throw check. An unrelated typed handler misses.
- [ ] Unimplemented and both Unsupported cases retain their identity and safe messages in source and imported consumers. The operator's private decline cannot be caught.
- [ ] All six acquisition failures are observable in the declared Result. Unavailable discloses no hidden arm. A malformed URI returns its reason without fabricated coordinates.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Extend the dynamic route fixture to all six sites, add a two-module visibility fixture and record the result branch, identity, Display and host projection of every remaining case.

## References

- Telos source · [`diagnostic/type_error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos) · [`diagnostic/unimplemented.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/unimplemented.telos) · [`feature/unsupported.telos`](../../../plans/universe/errors/source/universe/src/feature/unsupported.telos) · [`diagnostic/method_acquisition_error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/method_acquisition_error.telos) · [`reflect/uri.telos`](../../../plans/universe/errors/source/universe/src/reflect/uri.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`typeErrorsUseTheSameEvidenceThroughThrowRaiseAndCapture`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L152) · [`aDynamicRouteMissSurvivesTheRootCatch`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L211)
- Rust reference · [`bridge.rs · raise`](../../../plans/universe/errors/source/rust/src/bridge.rs#L33) · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179) · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87) · [`flow.rs · a_dynamic_receiver_crosses_the_boundary_once_before_normal_dispatch`](../../../plans/universe/errors/source/rust/tests/flow.rs#L122)
- Integration points · [`packages/universe/src/diagnostic/type_error.telos`](../../../../../packages/universe/src/diagnostic/type_error.telos) · [`telos-core/src/vm/send.rs`](../../../../../telos-core/src/vm/send.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/primitive/route_reflection.rs`](../../../../../telos-core/src/primitive/route_reflection.rs) · [`telos-core/src/primitive/uri.rs`](../../../../../telos-core/src/primitive/uri.rs) · [`telos-core/src/compiler/lib/expr.rs`](../../../../../telos-core/src/compiler/lib/expr.rs)
- Design and evidence · [existing structured errors](../../../plans/universe/errors/migration.md#existing-structured-errors) · [first experiment](../../../plans/universe/errors/verification.md#first-experiment)
