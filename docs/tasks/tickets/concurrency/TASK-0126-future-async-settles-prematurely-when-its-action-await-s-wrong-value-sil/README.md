# TASK-0126 — `Future.async` settles prematurely when its action `await`s — wrong value, silently

## Scope

`Future.async` settles prematurely when its action `await`s — wrong value, silently. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Follow the canonical ticket; retain original error record.

## Imported evidence

- [E007-async-await-missettle.md](../../../evidence/imported/errors/E007-async-await-missettle.md)
  - **Status:** FIXED — verified by C4/C5 terminal-completion regressions on 2026-09-09
  - **Severity:** **blocker** — the canonical `async { … await … }` composition returns garbage (`Some(None)`) with no error; wrong data propagates downstream

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
