# TASK-0054 — Running conflates executing and waiting for a child

## Scope

Running conflates executing and waiting for a child. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Original remediation historically implemented; reopen for a demonstrated recurrence, not merely an old log.

## Imported evidence

- [AUD-CONCURRENCY-005-fiber-running-state.md](../../../evidence/imported/audit/concurrency-control-2026-09-09/AUD-CONCURRENCY-005-fiber-running-state.md)
  - Severity: Medium
  - Confidence: Confirmed by live source and executable probes
  - Runtime impact: Executing and active-ancestor waiting share Running status.
  - Status: Reproduced; not fixed. No implementation changes in this audit.
  **Executable reproducer:** 10-state-inspection.rs (source-context reference: `evidence/probes/10-state-inspection.rs`), output (source-context reference: `evidence/probes/10-state-inspection.stdout`). It installs a read-only inspection primitive into a probe-only class, executes it inside a child Fiber, and checks heap status and buffers.
- [Later remediation record](../../../../implementation/CONC002-concurrency-control-and-failure-observability/C1-concurrency-control-and-failure-observability/CONC002.C1.P1-concurrency-control-remediation.md)

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
