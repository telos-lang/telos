# TASK-0118 — An unannotated `let mut` local read after an opaque call carried no type, so a closure returning it under-constrained its generic call

## Scope

An unannotated `let mut` local read after an opaque call carried no type, so a closure returning it under-constrained its generic call. This ticket tracks one reported issue, test outcome, or design question. Current status is in [ticket.json](ticket.json); historical evidence is not a current reproduction.

## Acceptance / next action

Historical disposition retained; reopen only if new evidence invalidates it.

## Imported evidence

- [mut-local-literal-underconstrains-closure.md](../../../evidence/imported/audit/mut-local-literal-underconstrains-closure.md)
  **Status:** fixed in `reconcile_binding_contract_for_opaque_current` (`telos-semantic/src/checker/binding.rs`). `packages/parse/tests/clients/dsl-test.telos` no longer annotates its `let mut` locals.
  Budget exhaustion and an under-constrained closure result in generic call inference still produce no diagnostic when the call status is otherwise unrecorded.

## Working notes

Append new observations, decisions, commands and results to [LOG.md](LOG.md). Add ticket-specific files under this folder as needed.
