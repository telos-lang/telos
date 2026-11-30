# TASK-0289 — Triage repeated_full_vms_reuse_global_compiler_work

## Scope

Triage repeated_full_vms_reuse_global_compiler_work. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-core --lib vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [lib failures](../../../evidence/imported/failures/2026-10-31-telos-partial-run-s01-member-const.md)
  | `vm::bootstrap::tests::repeated_full_vms_reuse_global_compiler_work` | `left: 4`, `right: 1` (canonical link count) | unreached. The ARTF005 checkpoint records one failure and two passes, judged a load-dependent flake |

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
