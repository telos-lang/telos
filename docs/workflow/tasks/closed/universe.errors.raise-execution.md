---
ticket_code: T0244
status: closed
priority: P0
work_unit: T2
gate: G2
decisions: [D1, D6, D7]
depends_on: [T0243]
---

# Lower a mediated raise and recover the original TypeError at the root

Closed · P0 · [T2](../../plans/universe/errors/implementation.md#t2-prove-one-structured-error-from-source-to-runtime) · [G2](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D6, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Check throw and raise](universe.errors.raise-checking.md).

## Scope

Deliver one structured guest condition through the existing root handler using the checked route. Keep this proof private until typed recovery and bridge behavior are ready.

## Implementation

1. Lower the operand once. Reuse the selected call route, including interception. Retire literal-only checks once semantic rejection owns all operands. Preserve source ranges and stack effects.
2. At the terminal native implementation retain the rooted payload, witness and cheap origin. A failed Dynamic check constructs the established boundary TypeError. Reuse the guest transfer path without formatter or cause sends.
3. Extend the live typed-route miss fixture with a root catch, explicit packing, throw and send. Compare interception counts, exact reified fields and the written locations in a fresh consumer.

## Acceptance criteria

- [x] The invalid call reports the expected union, actual nominal type, exact selector and zero-based slot. The original value survives a root catch without a second wrapper.
- [x] Direct and mediated forms agree on termination and payload. Each evaluation and forwarded interception occurs once. A rejected Dynamic value never enters the terminal raise route for that receiver.
- [x] A legacy witnessed class still works. A fatal fault bypasses the handler. No successful catch emits output, invokes guest presentation or loses the receiver across allocation.

## Verification

Run the focused native-decline test and a minimal provider/consumer test with provider source denied. Preserve the real `f(_)` baseline and distinguish the `read(_)` variant in `aDynamicRouteMissSurvivesTheRootCatch`. Attach both decoded operation records and captured fields.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/type_error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`aDynamicRouteMissSurvivesTheRootCatch`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L211)
- Rust reference · [`bridge.rs · raise`](../../plans/universe/errors/source/rust/src/bridge.rs#L33) · [`control.rs · Raised`](../../plans/universe/errors/source/rust/src/control.rs#L46) · [`flow.rs · a_dynamic_receiver_crosses_the_boundary_once_before_normal_dispatch`](../../plans/universe/errors/source/rust/tests/flow.rs#L122)
- Integration points · [`telos-core/src/compiler/lib/mod.rs`](../../../../telos-core/src/compiler/lib/mod.rs) · [`telos-core/src/modules/semantic_lowering.rs`](../../../../telos-core/src/modules/semantic_lowering.rs) · [`telos-core/src/primitive/error.rs`](../../../../telos-core/src/primitive/error.rs) · [`telos-core/src/vm/adt.rs`](../../../../telos-core/src/vm/adt.rs) · [`telos-core/src/vm/control.rs`](../../../../telos-core/src/vm/control.rs) · [`telos-core/tests/core/language/native_decline.rs`](../../../../telos-core/tests/core/language/native_decline.rs)
- Design and evidence · [first experiment](../../plans/universe/errors/verification.md#first-experiment) · [one operation behind throw and raise](../../plans/universe/errors/handling.md#one-operation-behind-throw-and-raise)

## Acceptance review

The native f(_) fixture checks the expected union, Wrong, the exact
selector and slot zero. The read(_) package fixture compares the same
TypeError through a root catch, explicit packing and both mediated forms.
After collection, the interceptor count is one per operation. Both
occurrences retain the original error, distinct origins and independent
identity. A rejected Dynamic throw never enters the interceptor. The
fresh process repeats the checks after source removal. Separate tests
exercise single evaluation, fatal bypass and no presentation on transfer.

See the [implementation and focused verification](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#approved-continuation).
