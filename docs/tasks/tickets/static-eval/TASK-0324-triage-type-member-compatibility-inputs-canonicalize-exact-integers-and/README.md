# TASK-0324 — Triage type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata

## Scope

Triage type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::foundations::exact_static_int::type_member_compatibility_inputs_canonicalize_exact_integers_and_survive_metadata -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [Appendix](../../../evidence/imported/failures/2026-11-20-gate-partial-run.md)
  Partial gate at ff67c633e; unattributed, no baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
