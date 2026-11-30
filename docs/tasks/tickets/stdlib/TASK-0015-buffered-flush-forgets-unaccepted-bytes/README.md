# TASK-0015 — Buffered flush forgets unaccepted bytes

## Scope

Buffered flush forgets unaccepted bytes. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [AUD-RUNTIME-007-buffered-writer-flush-contract.md](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-007-buffered-writer-flush-contract.md)
  Severity: High for data correctness. **Confirmed by source control flow; not executed.** Examined HEAD `1e22b57ff8cd0c61b12aeca4128671c9fabdef6e`. No source changes or tests in this slice.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
