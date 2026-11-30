# TASK-0171 — Triage repeated_row_parameter_conflict_is_rejected

## Scope

Triage repeated_row_parameter_conflict_is_rejected. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected` | `tests/semantic/support/fixture.rs:412:9` | assertion `left == right` failed: unexpected type.record.row_inference_conflict diagnostics | unreached (baseline run stopped) |
- [integration::record_row_polymorphism::repeated_row_parameter_conflict_is_rejected](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
