# TASK-0358 — Triage superclass_edit_recomputes_hierarchy_consumers_without_touching_unrelated_bodies

## Scope

Triage superclass_edit_recomputes_hierarchy_consumers_without_touching_unrelated_bodies. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::incremental::product_stability::superclass_edit_recomputes_hierarchy_consumers_without_touching_unrelated_bodies -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
