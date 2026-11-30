# TASK-0145 — Triage universe_future_rejects_incompatible_settlement_chaining_and_recovery

## Scope

Triage universe_future_rejects_incompatible_settlement_chaining_and_recovery. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery` | `tests/semantic/capabilities/generics.rs:616:9` | cs.tryResolve("wrong") must be rejected, diagnostics: {ModuleId { project: Universe, path: <root> }: [SemanticDiagnostic { code: AnnotationU | pre-existing (fails at cb6f3bf6b, partial run) |
- [capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [capabilities::generics::universe_future_rejects_incompatible_settlement_chaining_and_recovery](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.
- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
