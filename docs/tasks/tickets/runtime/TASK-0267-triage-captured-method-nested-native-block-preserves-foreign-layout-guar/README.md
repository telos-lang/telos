# TASK-0267 — Triage captured_method_nested_native_block_preserves_foreign_layout_guard

## Scope

Triage captured_method_nested_native_block_preserves_foreign_layout_guard. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-core --test core execution_family_runtime::captured_method_nested_native_block_preserves_foreign_layout_guard -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [Appendix](../../../evidence/imported/failures/2026-10-31-telos-partial-run-s01-member-const.md)
  Partial run; panic text absent for most rows, no baseline comparison.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
