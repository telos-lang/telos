# TASK-0053 — Stale ready entries abort the pump

## Scope

Stale ready entries abort the pump. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Original remediation historically implemented; reopen for a demonstrated recurrence, not merely an old log.

## Imported evidence

- [AUD-CONCURRENCY-004-stale-ready-queue.md](../../../evidence/imported/audit/concurrency-control-2026-09-09/AUD-CONCURRENCY-004-stale-ready-queue.md)
  - Severity: High
  - Confidence: Confirmed by live source and executable probes
  - Status: Reproduced; not fixed. No implementation changes in this audit.
- [E008-double-schedule-kills-run.md](../../../evidence/imported/errors/E008-double-schedule-kills-run.md)
  - **Status:** FIXED — verified by C1/C5 scheduler-admission regressions on 2026-09-09
  - **Severity:** **major** — program's own code succeeds, then the run dies with exit 1; contradicts the documented capture-not-propagate pump contract
  already-constructed `Fiber` with no dedup and no status check. After the first drain runs
- [Later remediation record](../../../../implementation/CONC002-concurrency-control-and-failure-observability/C1-concurrency-control-and-failure-observability/CONC002.C1.P1-concurrency-control-remediation.md)

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
