# TASK-0175 — Triage loop_control_error_reads_match_materialized_trap_paths

## Scope

Triage loop_control_error_reads_match_materialized_trap_paths. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths` | `tests/semantic/integration/phase_evidence.rs:869:5` | assertion `left == right` failed: each for loop has its own canonical Error read | unreached (baseline run stopped) |
- [integration::phase_evidence::loop_control_error_reads_match_materialized_trap_paths](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
