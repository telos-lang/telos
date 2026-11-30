# TASK-0176 — Triage static_while_uses_loop_control_work_and_rejects_while_true_as_static_control

## Scope

Triage static_while_uses_loop_control_work_and_rejects_while_true_as_static_control. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control` | `tests/semantic/integration/static_definition_bodies.rs:876:13` | WhileShort should reduce, got Invalid(AmbiguousExpressionSite { start: 1077, end: 1083 }) | unreached (baseline run stopped) |
- [integration::static_definition_bodies::static_while_uses_loop_control_work_and_rejects_while_true_as_static_control](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
