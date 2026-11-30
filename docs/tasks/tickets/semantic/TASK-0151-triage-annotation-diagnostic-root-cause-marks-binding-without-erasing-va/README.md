# TASK-0151 — Triage annotation_diagnostic_root_cause_marks_binding_without_erasing_value

## Scope

Triage annotation_diagnostic_root_cause_marks_binding_without_erasing_value. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value` | `tests/semantic/capabilities/authority.rs:767:5` | assertion failed: matches!(x.causal_invalidity, | pre-existing (fails at cb6f3bf6b, partial run) |
- [capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.
- [capabilities::authority::annotation_diagnostic_root_cause_marks_binding_without_erasing_value](../../../evidence/imported/failures/2026-10-26-semantic-baseline-partial.md)
  Matching failure at historical baseline cb6f3bf6b; not current baseline.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
