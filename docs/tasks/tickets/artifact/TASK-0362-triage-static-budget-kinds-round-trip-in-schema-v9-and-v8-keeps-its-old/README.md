# TASK-0362 — Triage static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set

## Scope

Triage static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test static_budget_kinds_round_trip_in_schema_v9_and_v8_keeps_its_old_tag_set -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [G-1](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Gate failure; baseline unknown.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
