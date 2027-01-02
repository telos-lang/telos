---
ticket_code: T0245
status: closed
priority: P0
work_unit: T3
gate: G3
decisions: [D6, D7, D8]
depends_on: [T0244]
---

# Retain exact targets, occurrence bindings and callback boundaries in try

Closed · P0 · [T3](../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery) · [G3](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D6, D7, D8](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Run the first structured raise](universe.errors.raise-execution.md).

## Scope

Extend `try` at the start of a statement while retaining the eager callback semantics of ordinary `on` and `ensure` sends. The preview also contains G8 syntax. Land only the handler changes here.

## Implementation

1. In `parse_try` retain a lexical type target or a distinct canonical catch-all. Preserve generic arguments, exact case selector, optional second binding and ranges for the clause, body and cleanup.
2. Wrap each prior eager send in a fresh closure. Mark synthetic boundaries so later return and propagation checks can distinguish an explicit nested closure. Update traversal, structural hashes and syntax consumers.
3. Reject an empty try, repeated catch, handlers after catch, malformed arity and repeated or nonfinal cleanup. Point diagnostics at the offending clause with a nested-try migration where appropriate.

## Acceptance criteria

- [x] `on Frame<Int> e`, `on IndexingError::Key(key: _) e, r`, one-name catch, two-name catch and cleanup alone parse with exact ranges.
- [x] A local declaration named Error cannot capture synthesized catch-all syntax. A written target still resolves lexically.
- [x] Three handlers and cleanup produce nested protected closures with the last send as the statement value. Plain calls named `on`, `catch` and `ensure` keep their old shape.

## Verification

Port the three handler tests from the parser preview to the AST test owner. Assert binder and target ranges after a multiline edit. Keep the existing postfix token behavior until G8.

## References

- Telos source · [`callable/closure.telos`](../../plans/universe/errors/source/universe/src/callable/closure.telos) · [`rust/preview/language.telos`](../../plans/universe/errors/source/rust/preview/language.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`preview/syntax.patch`](../../plans/universe/errors/source/rust/preview/syntax.patch) · [`syntax.rs · catch_has_hygienic_target_and_two_bindings`](../../plans/universe/errors/source/rust/preview/syntax.rs#L31)
- Integration points · [`telos-ast/src/ast.rs`](../../../../telos-ast/src/ast.rs) · [`telos-ast/src/parser.rs`](../../../../telos-ast/src/parser.rs) · [`telos-ast/src/structural_hash.rs`](../../../../telos-ast/src/structural_hash.rs) · [`telos-ast/tests/`](../../../../telos-ast/tests/)
- Design and evidence · [handlers](../../plans/universe/errors/handling.md#handlers) · [propagation without unwinding](../../plans/universe/errors/handling.md#propagation-without-unwinding)

## Acceptance evidence

Five parser tests cover the multiline generic and exact-case chain,
one and two bindings, the cleanup keyword and body, eager wrapper boundaries,
malformed ordering and ordinary calls. The checked-throw user-shadow test
also executes a written local Error target followed by a hygienic catch.
The postfix grammar is unchanged.

See the [acceptance review](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#acceptance-review) for the selected tests and private image.
