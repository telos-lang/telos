# TASK-0193 — Triage alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms

## Scope

Triage alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms` | `tests/semantic/integration/workspace.rs:1318:5` | assertion `left == right` failed | unreached (baseline run stopped) |
- [integration::workspace::alias_cycle_quarantine_preserves_unaffected_products_and_removes_retained_forms](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
