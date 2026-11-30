# TASK-0125 — Reading an inherited field reports "Read-before-write", and following the message's advice silently creates a second slot

## Scope

Reading an inherited field reports "Read-before-write", and following the message's advice silently creates a second slot. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [E006-inherited-field-diagnostic-shadowing.md](../../../evidence/imported/errors/E006-inherited-field-diagnostic-shadowing.md)
  - **Status:** OPEN — confirmed 2026-07-20 (reproduced under `target/debug/telos`, both halves)
  - **Severity:** major — diagnostics defect whose implied remedy introduces silent field shadowing. The *runtime* behaviour is spec-correct at every step; the defect is the path a user is steered down.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
