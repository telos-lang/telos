# TASK-0149 — Triage published_module_body_analysis_attaches_bindings_through_source_index

## Scope

Triage published_module_body_analysis_attaches_bindings_through_source_index. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index` | `tests/semantic/integration/source_index.rs:1330:13` | published module-body analysis; callables=[(CallableId { owner: Declaration(DeclarationId { module: ModuleId { project: Universe, path: <roo | unreached (baseline run stopped) |
- [integration::source_index::published_module_body_analysis_attaches_bindings_through_source_index](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
