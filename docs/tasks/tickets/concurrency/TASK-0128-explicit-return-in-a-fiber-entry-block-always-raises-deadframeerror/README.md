# TASK-0128 — Explicit `return` in a fiber entry block always raises `DeadFrameError`

## Scope

Explicit `return` in a fiber entry block always raises `DeadFrameError`. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [E009-return-in-fiber-entry-deadframe.md](../../../evidence/imported/errors/E009-return-in-fiber-entry-deadframe.md)
  - **Status:** OPEN — confirmed 2026-07-20 (reproduced under `target/debug/telos`, isolated by control)
  - **Severity:** **major** — the most natural early-exit form (`if (c) { return x }`) crashes the run on first `.call()`, with a message that never mentions fibers

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
