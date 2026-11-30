# TASK-0129 — Scheduler pumps swallow captured task errors; `await`'s quiescence diagnostic masks the real cause

## Scope

Scheduler pumps swallow captured task errors; `await`'s quiescence diagnostic masks the real cause. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Historical disposition retained; reopen only if new evidence invalidates it.

## Imported evidence

- [E010-pump-swallows-task-errors.md](../../../evidence/imported/errors/E010-pump-swallows-task-errors.md)
  - **Status:** FIXED — implemented and focused-tested 2026-09-09
  - **Severity:** **major** — a diagnostics defect, not a wrong value: the terminal error the user sees actively points away from the root cause

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
