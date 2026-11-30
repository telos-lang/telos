# TASK-0142 — Triage parser snapshot: error_display_trailing_garbage

## Scope

Triage parser snapshot: error_display_trailing_garbage. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Re-run cargo test -p telos-ast --test integration parser::error_display_trailing_garbage -- --exact --nocapture; confirm exactly one selected test and compare current parser contract before updating a snapshot.

## Imported evidence

- [F-009-ast-snapshot-module-token.md](../../../evidence/imported/failures/issues/F-009-ast-snapshot-module-token.md)
  Historical snapshot failure; baseline unconfirmed.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
