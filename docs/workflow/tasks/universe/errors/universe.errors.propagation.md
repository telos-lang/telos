---
ticket_code: T0279
status: planned
priority: P2
work_unit: T8
gate: G8
decisions: [D2, D6, D8, D10]
depends_on: [T0278, T0256, T0245]
---

# Parse and lower Result propagation as a single local return

Planned · P2 · [T8](../../../plans/universe/errors/implementation.md#t8-postfix-propagation-and-checked-conversion) · [G8](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D6, D8, D10](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Check explicit conversions](universe.errors.conversions.md) · [Compose application reports](universe.errors.reports.md) · [Parse typed handlers](../../closed/universe.errors.handler-syntax.md).

## Scope

Implement postfix `?` on canonical Result with a local Result return target. Give the short form the same evaluation order, cleanup and caller-visible result as the explicit match and return expansion.

## Implementation

1. Parse a standalone postfix token at call/index precedence without a separating newline. Preserve the token range, operand identity, optional labels, type syntax, `?.` and `??`. Require parentheses for a subsequent member send as in `(read()?).field`.
2. Check aliases, success type, nearest real callable, destination shape and conversion proof. Reject propagation directly in synthetic try, handler and cleanup callbacks. Permit a nested real Result-returning closure with its own target. Suggest explicit mapping, Option conversion, await or a named helper as applicable.
3. Lower once to a branch, unpacked success continuation and ordinary local error return. Convert only on failure. Preserve the chosen return owner through artifacts and emit no new VM exit kind. Check highlighting, fixes and useless tail use.

## Acceptance criteria

- [ ] Receiver, first argument, operand, conversion and later argument counters read `1, 1, 1, 1, 0` on converted failure and `1, 1, 1, 0, 1` on success. Success and error results agree with the expanded form even when the caller's success type differs.
- [ ] A local failure runs enclosing ensure once, with no throw or trace. A conversion that actually raises takes the normal raise path. A nested closure returns only from itself.
- [ ] Top level, incompatible getters and constructors, synthetic callbacks, Option, Future, Dynamic and missing or ambiguous conversions fail at the right ranges. Existing tokens parse unchanged. Imported execution and cold and incremental diagnostics agree.

## Verification

Port the preview parser cases to the AST suite. Pair short and expanded programs in semantic, lowering and runtime tests, capture branch and effect counts, and check that the feature-off build still accepts explicit code. Enable the syntax and generated conversions together only after G8 passes.

## References

- Telos source · [`rust/preview/language.telos`](../../../plans/universe/errors/source/rust/preview/language.telos) · [`result.telos`](../../../plans/universe/errors/source/universe/src/result.telos) · [`option.telos`](../../../plans/universe/errors/source/universe/src/option.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/report.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/report.telos) · [`callable/closure.telos`](../../../plans/universe/errors/source/universe/src/callable/closure.telos)
- Guest fixtures · [`forwardedPaymentStopsLaterWork`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L192)
- Rust reference · [`preview/syntax.patch`](../../../plans/universe/errors/source/rust/preview/syntax.patch) · [`syntax.rs · propagation_keeps_operand_and_token_range`](../../../plans/universe/errors/source/rust/preview/syntax.rs#L17) · [`flow.rs · Target`](../../../plans/universe/errors/source/rust/src/flow.rs#L100) · [`flow.rs · Propagate`](../../../plans/universe/errors/source/rust/src/flow.rs#L106) · [`flow.rs · Backend`](../../../plans/universe/errors/source/rust/src/flow.rs#L150) · [`flow.rs · propagation_has_a_unique_local_target_and_no_chaining`](../../../plans/universe/errors/source/rust/tests/flow.rs#L69) · [`flow.rs · lowering_splits_once_and_converts_only_in_the_failure_block`](../../../plans/universe/errors/source/rust/tests/flow.rs#L114)
- Integration points · [`telos-ast/src/lexer.rs`](../../../../../telos-ast/src/lexer.rs) · [`telos-ast/src/parser.rs`](../../../../../telos-ast/src/parser.rs) · [`telos-ast/src/ast.rs`](../../../../../telos-ast/src/ast.rs) · [`telos-ast/src/structural_hash.rs`](../../../../../telos-ast/src/structural_hash.rs) · [`telos-semantic/src/checker/expression.rs`](../../../../../telos-semantic/src/checker/expression.rs) · [`telos-semantic/src/checker/control.rs`](../../../../../telos-semantic/src/checker/control.rs) · [`telos-core/src/compiler/lib/expr.rs`](../../../../../telos-core/src/compiler/lib/expr.rs) · [`telos-core/src/compiler/lib/jumps.rs`](../../../../../telos-core/src/compiler/lib/jumps.rs)
- Design and evidence · [propagation without unwinding](../../../plans/universe/errors/handling.md#propagation-without-unwinding) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss) · [conversions are a separate promise](../../../plans/universe/errors/declarations.md#conversions-are-a-separate-promise)
