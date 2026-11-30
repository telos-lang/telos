# TASK-0124 — A non-local `return` through `bool_if_true`/`bool_if_false` comes back `Some`-wrapped

## Scope

A non-local `return` through `bool_if_true`/`bool_if_false` comes back `Some`-wrapped. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [E005-nonlocal-return-some-wrapped.md](../../../evidence/imported/errors/E005-nonlocal-return-some-wrapped.md)
  - **Status:** OPEN — confirmed 2026-07-20 (reproduced under `target/debug/telos`, isolated by two controls)
  - **Severity:** major — silent wrong answer, no error, reachable from ordinary code with no override anywhere

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
