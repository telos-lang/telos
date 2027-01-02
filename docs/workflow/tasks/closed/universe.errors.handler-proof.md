---
ticket_code: T0246
status: closed
priority: P0
work_unit: T3
gate: G3
decisions: [D1, D5, D6, D7]
depends_on: [T0245]
---

# Publish handler tests, binding types and result joins for both spellings

Closed · P0 · [T3](../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery) · [G3](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D5, D6, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Parse typed handlers](universe.errors.handler-syntax.md).

## Scope

Give handler sugar and direct callback calls the same validated membership test, callback contracts and result type.

## Implementation

1. Use the existing type-test proof for concrete, applied, grouping and exact-case targets. Resolve trait shorthand to its existential. Validate dynamic targets before running the protected operation.
2. Carry the refined payload type, optional Raised parameter, selector identity, callable arity and authorized test to lowering. Compute the result join of body and recovering handlers, excluding nonreturning branches.
3. Preserve callback-local returns, cleanup discard context and source occurrences for tools. Reject inaccessible or ambiguous tests without exposing hidden cases in diagnostics.

## Acceptance criteria

- [x] One- and two-argument handlers receive the promised types. A wrong second parameter, non-error target, missing proof, partial specialization and invalid arity each fail before body effects.
- [x] Only the top payload matches. A compatible cause alone and another case with the same base both miss. A group succeeds through its witness without user predicates.
- [x] A handler returning a narrow value and a handler returning Never give the same inferred tail type in both spellings. Imported and local cases agree after a visibility edit.

## Verification

Assert the exact test product and flow join in the shared semantic harness. Decode the same provider in a fresh process and compare applied target, binder slots, visibility and source ranges.

## References

- Telos source · [`callable/closure.telos`](../../plans/universe/errors/source/universe/src/callable/closure.telos) · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Telos tests · [`errors/scenarios.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Guest fixtures · [`groupHandlerAcceptsDataAndClassErrors`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L327)
- Rust reference · [`flow.rs · handler`](../../plans/universe/errors/source/rust/src/flow.rs#L69) · [`flow.rs · handlers_validate_the_second_parameter_and_attempt_retains_the_result_type`](../../plans/universe/errors/source/rust/tests/flow.rs#L52)
- Integration points · [`telos-semantic/src/checker/expression.rs`](../../../../telos-semantic/src/checker/expression.rs) · [`telos-semantic/src/checker/flow/graph.rs`](../../../../telos-semantic/src/checker/flow/graph.rs) · [`telos-semantic/src/artifact/operational.rs`](../../../../telos-semantic/src/artifact/operational.rs) · [`telos-core/src/typing/membership.rs`](../../../../telos-core/src/typing/membership.rs) · [`telos-core/src/primitive/block.rs`](../../../../telos-core/src/primitive/block.rs)
- Design and evidence · [handlers](../../plans/universe/errors/handling.md#handlers) · [behavioral oracles that are easy to miss](../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)

## Acceptance review

The checker publishes membership evidence on the target expression
after validating conformance. The source-denied test compares the exact
ErrResult selector, viewer, target type, target and binder ranges and
canonical Raised binding. The direct and sugar tests cover arity,
payload, second parameter and joins with Never. The two-parameter Failure
negative isolates partial application. Removing conformance invalidates
handler admission. Same-base cases, groups and a matching cause have
separate runtime controls.

The provider edit test withdraws the sum, then keeps it private while
exporting two exact case names independently. Withdrawing the labelled
case alias leaves the positional case and provider's local handler
available. Restoring access agrees with fresh compilation. This tests
name visibility. Construction privacy has a separate meaning.

See the [implementation and focused verification](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#approved-continuation).
