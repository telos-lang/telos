---
ticket_code: T0242
status: closed
priority: P0
work_unit: T2
gate: G2
decisions: [D1, D5, D9]
depends_on: [T0241]
---

# Establish handwritten Error witnesses, existential opening and BaseError

Closed · P0 · [T2](../../plans/universe/errors/implementation.md#t2-prove-one-structured-error-from-source-to-runtime) · [G2](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D5, D9](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Register the trait and alias](universe.errors.bootstrap.md).

## Scope

Prove ordinary conformances before introducing recipe generation. Use a handwritten TypeError, a product, a sum and a class as independent witnesses.

## Implementation

1. Check the required Display route, derived message, optional cause, code and help defaults, and final native `raise() -> Never`. Admit a compatible explicit getter and diagnose conflicting result types or overrides.
2. Implement `ErrorDetails` and `BaseError` as a read-only composition surface. Require subclasses and temporary legacy guest classes to declare their own Display and Error evidence.
3. Exercise generic constraints, a dispatchable grouping trait and packing and opening `AnyError`. Retain the concrete value and its original witness through an artifact boundary.

## Acceptance criteria

- [x] A data value without Debug, Eq or a class ancestor satisfies Error. A class with a matching method name alone fails. Incompatible `message` or `cause` getters and attempted final-slot replacements fail at their declarations.
- [x] A subclass using inherited getters and explicit conformances round-trips through `AnyError`. A missing subclass conformance fails even when the base is witnessed.
- [x] Manual formatting and `message` produce identical plain text without recursive dispatch. Reading the value twice creates no occurrence or trace.

## Verification

Pair semantic witness assertions with a source-denied consumer using the class adapter and generic wrapper. Adapt `groupHandlerAcceptsDataAndClassErrors` to handwritten evidence for G2. Full typed recovery belongs to G3.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/type_error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos)
- Telos tests · [`errors/scenarios.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Guest fixtures · [`groupHandlerAcceptsDataAndClassErrors`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L327)
- Rust reference · [`flow.rs · Proof`](../../plans/universe/errors/source/rust/src/flow.rs#L7) · [`bridge.rs · Checked`](../../plans/universe/errors/source/rust/src/bridge.rs#L20) · [`control.rs · Payload`](../../plans/universe/errors/source/rust/src/control.rs#L34)
- Integration points · [`telos-semantic/src/checker/expression.rs`](../../../../telos-semantic/src/checker/expression.rs) · [`telos-semantic/src/core_surface/`](../../../../telos-semantic/src/core_surface/) · [`telos-core/src/typing/membership.rs`](../../../../telos-core/src/typing/membership.rs) · [`packages/universe/src/text/format.telos`](../../../../packages/universe/src/text/format.telos) · [`telos-semantic/tests/semantic/README.md`](../../../../telos-semantic/tests/semantic/README.md)
- Design and evidence · [a small public contract](../../plans/universe/errors/declarations.md#a-small-public-contract) · [classes at an integration boundary](../../plans/universe/errors/declarations.md#classes-at-an-integration-boundary) · [first experiment](../../plans/universe/errors/verification.md#first-experiment)

## Acceptance evidence

The declaration test checks six exact diagnostic ranges. The mixed
consumer compares the Display and Error witnesses of the same class,
generic product and witnessed legacy object. It reads the message twice,
checks that Raised.current stays empty and catches both PluginIssue
implementations through a group after collection. The provider and consumer
source trees are removed before execution in a new process. Direct access to
a header obligation through an erased receiver is a separate limitation
recorded in the walkthrough.

See the [acceptance review](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#acceptance-review) for the selected tests and private image.
