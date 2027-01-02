---
ticket_code: T0252
status: closed
priority: P0
work_unit: T4
gate: G4
decisions: [D2, D3, D6, D7]
depends_on: [T0249, T0251]
---

# Warn on unobserved Results and verify the coordinated bridge cutover

Closed · P0 · [T4](../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries) · [G4](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D3, D6, D7](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Fix Result and Option extraction](universe.errors.extraction.md) · [Preserve asynchronous failures](universe.errors.async.md).

## Scope

Diagnose discarded outcomes at their actual use and complete the G2–G4 compatibility check before exposing the new bridge APIs together.

## Implementation

1. Classify a discarded Result using normalized types and statement position. Include a discarded inner Result after capture and the ignored return of an ensure callback. Keep diagnostic evidence advisory.
2. Point at the lost result. Offer explicit handling, forwarding or intentional discard after checking the surrounding type. Preserve a computed operand's side effects. Never choose a winning close error on the user's behalf.
3. Run a mixed client with a handwritten data error, a witnessed legacy class, a broad catch, extraction and asynchronous capture against one candidate image. Inventory remaining transitional class witnesses.

## Acceptance criteria

- [x] Discarding a returned failure warns once. Matching, returning, passing onward or `let _ =` suppresses the warning. A raise inside the discarded expression still escapes.
- [x] A failed close returned from cleanup leaves the original outcome intact. Explicit `close.get()` can replace it and retain displacement. No automatic rewrite changes this choice.
- [x] A cold and strict-image client agree on D1–D3 and D6–D7. Every remaining legacy guest class has explicit conformance before the coordinated surface becomes available.

## Verification

Assert positive and negative diagnostic ranges, including aliases and nested closures. Record the G2–G4 client matrix separately from the lint tests and keep the previous image pair available until it passes.

## References

- Telos source · [`result.telos`](../../plans/universe/errors/source/universe/src/result.telos) · [`callable/function.telos`](../../plans/universe/errors/source/universe/src/callable/function.telos) · [`collection/bytes.telos`](../../plans/universe/errors/source/universe/src/collection/bytes.telos)
- Telos tests · [`errors/experience.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`flow.rs · ResultShape`](../../plans/universe/errors/source/rust/src/flow.rs#L81) · [`control.rs · ensure`](../../plans/universe/errors/source/rust/src/control.rs#L257) · [`assist.rs · EditError`](../../plans/universe/errors/source/rust/src/assist.rs#L11)
- Integration points · [`telos-semantic/src/checker/statement.rs`](../../../../telos-semantic/src/checker/statement.rs) · [`telos-semantic/src/checker/expression.rs`](../../../../telos-semantic/src/checker/expression.rs) · [`telos-semantic/src/checker/flow/graph.rs`](../../../../telos-semantic/src/checker/flow/graph.rs) · [`telos-diagnostics/src/`](../../../../telos-diagnostics/src/) · [`telos-lsp/src/code_actions.rs`](../../../../telos-lsp/src/code_actions.rs)
- Design and evidence · [when a failure goes unobserved](../../plans/universe/errors/handling.md#when-a-failure-goes-unobserved) · [cleanup is an exit rule](../../plans/universe/errors/handling.md#cleanup-is-an-exit-rule)

## Acceptance review

The diagnostic uses the resolved Result declaration and the discarded
expression range. The tests cover aliases, cases, nested and captured
values, return, argument, matching, intentional discard and both cleanup
choices. No automatic rewrite is offered.

The mixed client agrees on a cold Universe, a strict private image and
a fresh source-denied process. It composes attempt with conditional get,
checks class and data failures, exact recovery, independent observations
and asynchronous settlement. The inventory found both explicit Error
and Display conformances for all 31 transitional classes including the
root. G9 retains responsibility for removing the old prelude and Fiber.try.

See the [implementation and focused verification](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#approved-continuation).
