# TASK-0003 — GC tracing omits retained lexical and layout authority

## Scope

GC tracing omits retained lexical and layout authority. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [AUD-RUNTIME-003-gc-misses-authority-edges.md](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-003-gc-misses-authority-edges.md)
  - Severity: High
  - Confidence: Confirmed missing lexical-class edge; related omitted fields confirmed by source inspection

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
