# TASK-0120 — `block_ensure` frees the protected block's pending result if the cleanup collects

## Scope

`block_ensure` frees the protected block's pending result if the cleanup collects. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Historical disposition retained; reopen only if new evidence invalidates it.

## Imported evidence

- [E001-gc-ensure-temp-root-uaf.md](../../../evidence/imported/errors/E001-gc-ensure-temp-root-uaf.md)
  - **Status:** **FIXED** at `cdd2117` (*"fix(vm): commit temp_roots GC escape-hatch"*) — verified
  - **Severity:** blocker — hard crash of a valid program (`dangling ObjRef` panic, defined, not UB)

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
