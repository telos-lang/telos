# TASK-0421 — Constant-pool `LargeInt` GC roots

## Scope

Constant-pool `LargeInt` GC roots. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Recheck this specific behavior against current source and accepted contract; record a minimal discriminator and its exact result. If applicable, resolve or explicitly defer this issue with evidence.

## Imported evidence

- [Constant-pool `LargeInt` GC roots](../../../evidence/imported/deferred/numeric-followups.md)
  | Constant-pool `LargeInt` GC roots | Must be verified against the compiled-constant lifetime; guessing risks dangling heap references. | Before compile-time LargeInt constants ship: prove tracing or add a root and a GC-stress golden. |

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
