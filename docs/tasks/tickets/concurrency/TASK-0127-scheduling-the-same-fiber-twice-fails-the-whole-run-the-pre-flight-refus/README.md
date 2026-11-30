# TASK-0127 — Scheduling the same fiber twice fails the whole run — the pre-flight refusal rides the failure channel

## Scope

Scheduling the same fiber twice fails the whole run — the pre-flight refusal rides the failure channel. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Follow the canonical ticket; retain original error record.

## Imported evidence

- [E008-double-schedule-kills-run.md](../../../evidence/imported/errors/E008-double-schedule-kills-run.md)
  - **Status:** FIXED — verified by C1/C5 scheduler-admission regressions on 2026-09-09
  - **Severity:** **major** — program's own code succeeds, then the run dies with exit 1; contradicts the documented capture-not-propagate pump contract
  already-constructed `Fiber` with no dedup and no status check. After the first drain runs

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
