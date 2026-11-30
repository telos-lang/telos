# TASK-0288 — Triage retained_random_fixture_replacement_publishes_current_source

## Scope

Triage retained_random_fixture_replacement_publishes_current_source. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-core --lib modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [lib failures](../../../evidence/imported/failures/2026-10-31-telos-partial-run-s01-member-const.md)
  | `modules::compile_session::tests::retained_random_fixture_replacement_publishes_current_source` | `GenericEvidenceLayout("missing runtime conformance recipe for semantic slot 0 ...")` | unreached. Matches a documented incident: LANG007.C4.P4 stdlib-random (source-context reference: `../implementation/LANG007/LANG007.C4/LANG007.C4.P4/random/stdlib-random-implementation-incident.md`) |

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
