# TASK-0004 — Validate host send argument shape before native activation

## Scope

Validate host send argument shape before native activation. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [Wrong-arity host invocation](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-004-native-entry-validation.md)
  - Severity: High for the native extension boundary; source reachability of unbounded native-only recursion remains unverified
  - Confidence: Confirmed through public VM APIs and a bounded test primitive

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
