---
ticket_code: T0250
status: closed
priority: P0
work_unit: T4
gate: G4
decisions: [D1, D2, D6, D7]
depends_on: [T0248]
---

# Refine Function.attempt and preserve occurrences with attemptRaised

Closed · P0 · [T4](../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries) · [G4](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D6, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Execute handlers and cleanup](universe.errors.control.md).

## Scope

Refine capture from the actual zero-argument call route. Keep the fallback for an erased Function and the distinction between returning a failure and raising one.

## Implementation

1. Resolve zero-argument applicability and the success type before installing an activation. Give `attempt()` the failure type AnyError and `attemptRaised()` the occurrence type Raised.
2. Implement both through the checked handler path, preserving one invocation, ordinary returns and outer control transfers. Preserve the Dynamic bridge only for genuinely erased callables.
3. Carry callable evidence through imported bound methods, closures and generic result types. Link captured source ranges to the originating call.

## Acceptance criteria

- [x] A known required argument is rejected without invoking the body. Erased calls validate arity once. A known callable returning T retains T after capture.
- [x] A returned error object is Ok. Returning `Result::Error` yields a nested Result with no flattening. A guest raise becomes one failure in the requested form.
- [x] Value capture carries no hidden occurrence. Occurrence capture preserves first origin and rethrow identity. Private decline and fatal termination cannot be captured.

## Implementation in the consolidation candidate

The checker fixes the success argument from a known zero-argument route,
including a bound family imported from an artifact. Generic application
publishes the same argument used to construct the Result. Erasing the
receiver to Function selects Dynamic and defers arity validation to the
ordinary call. The capture fixture checks return values, nested failures,
invocation counts, producer identity and the absence of a current raise
after value capture. Negative cases reject required arguments and a
caller-supplied success type.

See the [DIAG001.C1.P2 evidence](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#debug-verification-for-the-cutover).

## Verification

Strict private Universe SHA-256
`361db6da180f69b00ea10831eac7d39337d70c443da1974a1ced7895e9017d31` on the debug pair.
Native surface check passed for 607 declarations. The parser passed 3/3,
semantic existential checks 28/28 and selected core library tests 36/36.
Errors passed 21/21 positive and 13/13 negative cases. Concurrency passed
147/147 positive and 19/19 negative cases. Both source-denied tests passed
(2/2), as did the CLI traceback check (1/1 with `CARGO_INCREMENTAL=0`).

Compare the typed capture and rethrow cases in `experience.telos` with an explicit `on(Error)` wrapper. Use invocation counters, decoded signatures and a failing dynamic route with no applicable arm.

## References

- Telos source · [`callable/function.telos`](../../plans/universe/errors/source/universe/src/callable/function.telos) · [`callable/closure.telos`](../../plans/universe/errors/source/universe/src/callable/closure.telos) · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`typeErrorsUseTheSameEvidenceThroughThrowRaiseAndCapture`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L152)
- Rust reference · [`flow.rs · attempt`](../../plans/universe/errors/source/rust/src/flow.rs#L85) · [`control.rs · attempt_raised`](../../plans/universe/errors/source/rust/src/control.rs#L231) · [`runtime.rs · misses_preserve_identity_and_only_an_outer_handler_sees_the_new_raise`](../../plans/universe/errors/source/rust/tests/runtime.rs#L72)
- Integration points · [`packages/universe/src/callable/function.telos`](../../../../packages/universe/src/callable/function.telos) · [`packages/universe/src/callable/closure.telos`](../../../../packages/universe/src/callable/closure.telos) · [`telos-semantic/src/checker/expression.rs`](../../../../telos-semantic/src/checker/expression.rs) · [`telos-core/src/primitive/block.rs`](../../../../telos-core/src/primitive/block.rs) · [`telos-core/src/vm/control.rs`](../../../../telos-core/src/vm/control.rs)
- Design and evidence · [a deliberate bridge in each direction](../../plans/universe/errors/handling.md#a-deliberate-bridge-in-each-direction) · [first experiment](../../plans/universe/errors/verification.md#first-experiment)

## Acceptance evidence

The capture and negative fixtures establish callable applicability
and nested success types. The source-denied mixed consumer also checks a
bound method loaded from its provider. The canonical-image diagnostic test
observes the inner Result of a successful capture at its written range.

See the [acceptance review](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#acceptance-review) for the selected tests and private image.

### Current private debug verification

Debug CLI and strict private Universe at
`ca89470cbf9b2630e1321418715477a7c4bf67c424d3daf98bb6d0a61c22fcd7`.
The 50 library tests and 33 core integration tests passed. The focused
proxy and source-denied package selection passed 2/2, with the legacy
proxy also in the 33. The errors corpus passed 23 positive and 16
negative cases. Concurrency passed 147 positive and 19 negative cases.
Both CLI traceback tests and the provider visibility test passed with
`CARGO_INCREMENTAL=0`.
See the [final receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#final-coordinated-verification)
for the build, earlier failures and exact test selections.
