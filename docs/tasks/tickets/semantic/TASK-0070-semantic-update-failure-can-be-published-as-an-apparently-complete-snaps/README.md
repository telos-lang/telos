# TASK-0070 — Semantic update failure can be published as an apparently complete snapshot

## Scope

Semantic update failure can be published as an apparently complete snapshot. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [INC-007-semantic-update-failure-disguised-as-complete-snapshot.md](../../../evidence/imported/audit/type-system-2026-10-12/incidents/INC-007-semantic-update-failure-disguised-as-complete-snapshot.md)
  **Severity:** High / P1; potential P0 if failure is provably user-triggerable and a compiler consumer accepts the fallback as successful semantic authority
  **Confidence:** High for the fallback/consumer control flow; trigger frequency and executable exploitability unverified
  **Status:** Source-confirmed conditional failure-containment defect; forced-failure and end-to-end reproduction pending
  - `telos-semantic/src/snapshot.rs`: `SnapshotStatus::{Complete, Partial}` (around 128–145), `new_with_callable_analyses` (295–356) initializes `status: Complete`; `has_errors` (869–873) checks only diagnostics for severity Error.
  Implementation present, acceptance still open in source.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
