---
ticket_code: T0239
status: closed
priority: P0
work_unit: T1
gate: G1
decisions: [D1, D2, D3, D6, D7, D11]
depends_on: []
---

# Record source, image and host behavior before changing the ABI

Closed · P0 · [T1](../../plans/universe/errors/implementation.md#t1-baseline-and-specification-changes) · [G1](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D3, D6, D7, D11](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Ready to start. This ticket has no prerequisites.

## Scope

Give each breaking behavior an observed baseline on the prior supported compiler and its matching Universe image. The isolated reference crate supplies target examples only.

## Implementation

1. Record revision, dirty inputs, toolchain, image identity, contract mode and output policy. Refresh the class, constructor, catch, Result, provider and native-producer inventory, including hidden `.telos` module roots.
2. Build disposable provider and consumer projects with a legacy subclass, a typed route miss, a returned failure, a shadow `error` attribute and an unrelated `raise()`. Save their source, artifact and host observations separately.
3. Preserve an assembled reference package beside the source snapshot before the hierarchy changes. The [reference checker](../../plans/universe/errors/source/verify.py) expects the 31-class baseline. Document any difference before comparing a new checkout.
4. Capture negative probes for nonzero UTF-8 offsets, invalid selectors, arbitrary Result payloads, failing cleanup, disabled contracts and secret-bearing Debug. Pin exact selectors and expected differences for later tickets.

## Acceptance criteria

- [x] The ledger reconciles the review baseline of 31 descendants, five structured data errors and 61 VM variants with current source. Every difference has a producer and owner.
- [x] The typed-route probe records its expected union, actual type, selector, slot, caught value, output and exit. An absent selector produces a distinct observation.
- [x] Each probe has a completed observation or an exact baseline blocker with command and diagnostic. A blocked probe stays open for evidence and cannot count as a passing release check.

## Verification

Start with `typed_route_miss_raises_catchable_structured_type_error` and the existing first-match corpus case. Save nonzero selection counts, stdout and stderr separately. Attach the fixture locations and prior compiler/image pair to the execution record.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`result.telos`](../../plans/universe/errors/source/universe/src/result.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`runtime.rs · native_decode_is_strict_and_keeps_byte_offsets`](../../plans/universe/errors/source/rust/tests/runtime.rs#L30) · [`flow.rs · resolve`](../../plans/universe/errors/source/rust/src/flow.rs#L42)
- Integration points · [`packages/universe/src/diagnostic/error.telos`](../../../../packages/universe/src/diagnostic/error.telos) · [`telos-core/src/error.rs`](../../../../telos-core/src/error.rs) · [`telos-core/tests/core/language/native_decline.rs`](../../../../telos-core/tests/core/language/native_decline.rs) · [`telos-core/src/primitive/selector.rs`](../../../../telos-core/src/primitive/selector.rs) · [`telos-core/src/primitive/bytes.rs`](../../../../telos-core/src/primitive/bytes.rs)
- Design and evidence · [three concrete compatibility probes](../../plans/universe/errors/current-state.md#three-concrete-compatibility-probes) · [refresh before cutover](../../plans/universe/errors/inventory.md#refresh-before-cutover) · [focused commands for implementation](../../plans/universe/errors/verification.md#focused-commands-for-implementation)

## Execution evidence

See the [G1 receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md), [decision map](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-contracts.md) and [rollback boundary](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-handoff.md).
