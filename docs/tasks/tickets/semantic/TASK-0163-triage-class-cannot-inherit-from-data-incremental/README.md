# TASK-0163 — Triage class_cannot_inherit_from_data_incremental

## Scope

Triage class_cannot_inherit_from_data_incremental. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::adts::data_declarations::class_cannot_inherit_from_data_incremental -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `adts::data_declarations::class_cannot_inherit_from_data_incremental` | `tests/semantic/adts/data_declarations.rs:1373:60` | diagnostics expected in update 2 | pre-existing (fails at cb6f3bf6b, partial run) |
- [adts::data_declarations::class_cannot_inherit_from_data_incremental](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [adts::data_declarations::class_cannot_inherit_from_data_incremental](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
