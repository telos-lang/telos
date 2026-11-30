# TASK-0190 — Triage imported_binding_use_resolves_to_exported_declaration_not_local_import_site

## Scope

Triage imported_binding_use_resolves_to_exported_declaration_not_local_import_site. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site` | `tests/semantic/integration/imported_resolution.rs:53:5` | assertion `left == right` failed | unreached (baseline run stopped) |
- [integration::imported_resolution::imported_binding_use_resolves_to_exported_declaration_not_local_import_site](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
