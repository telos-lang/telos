# TASK-0287 — Triage temporary_current_loaded_publication_allocation_census

## Scope

Triage temporary_current_loaded_publication_allocation_census. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-core --lib modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [lib failures](../../../evidence/imported/failures/2026-10-31-telos-partial-run-s01-member-const.md)
  | `modules::canonical_artifact::temporary_loaded_publication_allocation_census::temporary_current_loaded_publication_allocation_census` | `query census allocator boundary must be zero` (left `0`, right `434810`) | unreached. The ARTF005 checkpoint (source-context reference: `../implementation/ARTF005-telosdoc-semantic-docsite/C1-semantic-docsite/CHECKPOINT.md`) records this census failing on main tip `23a38e316`, under a different assertion. The global allocator counts other threads too, so parallel runs can disturb it |

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
