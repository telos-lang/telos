# TASK-0021 — Raw module rerun can retain stale open captures

## Scope

Raw module rerun can retain stale open captures. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [AUD-RUNTIME-013-raw-run-capture-reuse.md](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-013-raw-run-capture-reuse.md)
  - Severity: Medium
  - Confidence: Source-confirmed hazard; runtime sequence pending.
- [### L05 — Raw execution reuse after an error](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-S2-uninvestigated-leads-and-insights.md)
  Earlier lead; later incident is primary.
- [AUDIT-L05-raw-run-reuse-and-capture-lifetime.md](../../../evidence/imported/audit/runtime-2026-09-07/AUDIT-L05-raw-run-reuse-and-capture-lifetime.md)
  Follow-up investigation of the same reported behavior.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
