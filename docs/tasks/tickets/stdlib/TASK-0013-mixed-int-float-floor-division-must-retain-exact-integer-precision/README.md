# TASK-0013 — Mixed Int/Float floor division must retain exact integer precision

## Scope

Mixed Int/Float floor division must retain exact integer precision. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [Mixed floor division](../../../evidence/imported/audit/runtime-2026-09-07/AUD-RUNTIME-006-numeric-domain-contracts.md)
  - Severity: High for arithmetic correctness.
  - Confidence: Confirmed through valid-arity public VM sends to shipping native methods.
  The normative numeric tower (source-context reference: `../../spec/library/numbers/numeric-tower.md`), sections 5.2 and 6.2, explicitly requires exact represented-value floor division, including mixed operands beyond 2^53, and floor remainder with the divisor's sign. These are implementation divergences from those rules; specification status is not evidence of implementation completion.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
