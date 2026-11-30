# TASK-0158 — Triage map_expansion_does_not_fabricate_record_row

## Scope

Triage map_expansion_does_not_fabricate_record_row. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::foundations::expression_composition::map_expansion_does_not_fabricate_record_row -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `foundations::expression_composition::map_expansion_does_not_fabricate_record_row` | `tests/semantic/foundations/expression_composition.rs:619:5` | assertion failed: matches!(fixture.binding(run, "result").current, TypeKnowledge::Unknown(_)) | pre-existing (fails at cb6f3bf6b, partial run) |
- [foundations::expression_composition::map_expansion_does_not_fabricate_record_row](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [foundations::expression_composition::map_expansion_does_not_fabricate_record_row](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.
- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
