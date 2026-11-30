# TASK-0181 — Triage mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract

## Scope

Triage mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract` | `tests/semantic/incremental/pack_types.rs:359:5` | assertion `left != right` failed: Map constructor changes must invalidate the dependent Pack contract | pre-existing (fails at cb6f3bf6b, partial run) |
- [incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [incremental::pack_types::mapped_pack_constructor_edit_matches_cold_analysis_and_changes_contract](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
