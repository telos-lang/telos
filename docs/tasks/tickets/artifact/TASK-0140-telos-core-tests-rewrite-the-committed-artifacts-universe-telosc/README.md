# TASK-0140 — telos-core tests rewrite the committed `artifacts/universe.telosc`

## Scope

telos-core tests rewrite the committed `artifacts/universe.telosc`. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Historical disposition retained; reopen only if new evidence invalidates it.

## Imported evidence

- [F-007-universe-artifact-rebuilt.md](../../../evidence/imported/failures/issues/F-007-universe-artifact-rebuilt.md)
  **Status:** resolved (`352e7e8dd`, option A). The cause (stale fingerprints after the signature-hash change) is probable, not confirmed. The regenerated artifact is committed with that change, and a re-run of `canonical-bootstrap-stack` leaves its hash unchanged.
  After a `telos-core` test run, `git status` shows `M artifacts/universe.telosc`. No source file for the artifact was edited.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
