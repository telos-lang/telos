# TASK-0170 — Triage legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains

## Scope

Triage legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run the exact test at an identified current revision; verify it selected one test. cargo test -p telos-semantic --test semantic semantic::integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains -- --exact --nocapture. If it fails, isolate the cause, compare a matching baseline if claiming regression, and repair or supersede with a linked root-cause ticket. A renamed/removed test needs a replacement discriminator, not a silent pass.

## Imported evidence

- [F-003](../../../evidence/imported/failures/2026-10-26-semantic-full-run.md)
  | `integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains` | `tests/semantic/integration/metadata.rs:1571:9` | assertion failed: matches!(exporter.export_type_form(record), | unreached (baseline run stopped) |
- [integration::metadata::legacy_record_metadata_fails_closed_for_non_symbol_keys_and_domains](../../../evidence/imported/failures/2026-10-26-semantic-full-run-panics.md)
  Full panic appendix.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
