# TASK-0020 — Resource close loses idempotency after slot reuse

## Scope

Resource close loses idempotency after slot reuse. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [AUD-RUNTIME-012-resource-close-after-reuse.md](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-012-resource-close-after-reuse.md)
  - Severity: High
  - Confidence: Confirmed table-level sequence and public execution failure.
- [## L26 — Resource close loses idempotency after slot reuse](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-S5-stream-lifecycle-leads.md)
  Earlier lead; later incident is primary.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
