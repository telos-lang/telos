# TASK-0322 — Triage record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field

## Scope

Triage record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::foundations::diagnostic_presentation::record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
