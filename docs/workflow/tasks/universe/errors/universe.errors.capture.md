---
ticket_code: T0250
status: planned
priority: P0
work_unit: T4
gate: G4
decisions: [D1, D2, D6, D7]
depends_on: [T0248]
---

# Refine Function.attempt and preserve occurrences with attemptRaised

Planned · P0 · [T4](../../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries) · [G4](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D6, D7](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Execute handlers and cleanup](universe.errors.control.md).

## Scope

Refine capture from the actual zero-argument call route. Keep the fallback for an erased Function and the distinction between returning a failure and raising one.

## Implementation

1. Resolve zero-argument applicability and the success type before installing an activation. Give `attempt()` the failure type AnyError and `attemptRaised()` the occurrence type Raised.
2. Implement both through the checked handler path, preserving one invocation, ordinary returns and outer control transfers. Preserve the Dynamic bridge only for genuinely erased callables.
3. Carry callable evidence through imported bound methods, closures and generic result types. Link captured source ranges to the originating call.

## Acceptance criteria

- [ ] A known required argument is rejected without invoking the body. Erased calls validate arity once. A known callable returning T retains T after capture.
- [ ] A returned error object is Ok. Returning `Result::Error` yields a nested Result with no flattening. A guest raise becomes one failure in the requested form.
- [ ] Value capture carries no hidden occurrence. Occurrence capture preserves first origin and rethrow identity. Private decline and fatal termination cannot be captured.

## Verification

Compare the typed capture and rethrow cases in `experience.telos` with an explicit `on(Error)` wrapper. Use invocation counters, decoded signatures and a failing dynamic route with no applicable arm.

## References

- Telos source · [`callable/function.telos`](../../../plans/universe/errors/source/universe/src/callable/function.telos) · [`callable/closure.telos`](../../../plans/universe/errors/source/universe/src/callable/closure.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`typeErrorsUseTheSameEvidenceThroughThrowRaiseAndCapture`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L152)
- Rust reference · [`flow.rs · attempt`](../../../plans/universe/errors/source/rust/src/flow.rs#L85) · [`control.rs · attempt_raised`](../../../plans/universe/errors/source/rust/src/control.rs#L231) · [`runtime.rs · misses_preserve_identity_and_only_an_outer_handler_sees_the_new_raise`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L72)
- Integration points · [`packages/universe/src/callable/function.telos`](../../../../../packages/universe/src/callable/function.telos) · [`packages/universe/src/callable/closure.telos`](../../../../../packages/universe/src/callable/closure.telos) · [`telos-semantic/src/checker/expression.rs`](../../../../../telos-semantic/src/checker/expression.rs) · [`telos-core/src/primitive/block.rs`](../../../../../telos-core/src/primitive/block.rs) · [`telos-core/src/vm/control.rs`](../../../../../telos-core/src/vm/control.rs)
- Design and evidence · [a deliberate bridge in each direction](../../../plans/universe/errors/handling.md#a-deliberate-bridge-in-each-direction) · [first experiment](../../../plans/universe/errors/verification.md#first-experiment)
