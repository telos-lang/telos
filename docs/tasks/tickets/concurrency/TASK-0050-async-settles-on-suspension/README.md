# TASK-0050 — Async settles on suspension

## Scope

Async settles on suspension. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Original remediation historically implemented; reopen for a demonstrated recurrence, not merely an old log.

## Imported evidence

- [AUD-CONCURRENCY-001-async-completion-observer.md](../../../evidence/imported/audit/concurrency-control-2026-09-09/AUD-CONCURRENCY-001-async-completion-observer.md)
  - Severity: High
  - Confidence: Confirmed by live source and executable probes
  - Status: Reproduced; not fixed. No implementation changes in this audit.
- [E007-async-await-missettle.md](../../../evidence/imported/errors/E007-async-await-missettle.md)
  - **Status:** FIXED — verified by C4/C5 terminal-completion regressions on 2026-09-09
  - **Severity:** **blocker** — the canonical `async { … await … }` composition returns garbage (`Some(None)`) with no error; wrong data propagates downstream
- [Later remediation record](../../../../implementation/CONC002-concurrency-control-and-failure-observability/C1-concurrency-control-and-failure-observability/CONC002.C1.P1-concurrency-control-remediation.md)

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
