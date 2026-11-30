# TASK-0123 — `Future#await` can never suspend a fiber; its own wrapper trips the restricted-yield guard

## Scope

`Future#await` can never suspend a fiber; its own wrapper trips the restricted-yield guard. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Historical disposition retained; reopen only if new evidence invalidates it.

## Imported evidence

- [E004-await-cannot-suspend.md](../../../evidence/imported/errors/E004-await-cannot-suspend.md)
  - **Status:** **FIXED** at `f479189` — verified 2026-07-19: all three repros below now behave
  - **Severity:** blocker — the feature's central operation could not execute; two secondary failure modes (silent hang, cross-waiter corruption)

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
