# TASK-0122 — `System.schedule` pump resumes an arity-1 entry with zero args, failing the run

## Scope

`System.schedule` pump resumes an arity-1 entry with zero args, failing the run. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [E003-schedule-pump-arity.md](../../../evidence/imported/errors/E003-schedule-pump-arity.md)
  - **Status:** OPEN — confirmed 2026-07-19; **re-confirmed at HEAD 2026-07-20**. Two details sharpened: the terminal message is `Method try expected 1 argument, got 0` — attributed to a `try` the user never wrote — and the `?` aborts the **rest of the drain queue**, so every later-scheduled task is silently dropped. See also E008 (source-context reference: `E008-double-schedule-kills-run.md`): same channel confusion (resume-refusal vs entry failure), and the same boundary answer applies — validate arity at `System.schedule(_)` time, where the user's line is on the stack
  - **Severity:** minor — fails the run *after* the program's own code succeeded

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
