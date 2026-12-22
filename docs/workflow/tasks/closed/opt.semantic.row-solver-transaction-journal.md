---
ticket_code: T0120
---

# opt.semantic.row-solver-transaction-journal — Replace row-solver clone-and-commit with a delta rollback journal

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Resource correctness sibling: [opt.semantic.preserve-resource-outcomes-and-budget-provenance](opt.semantic.preserve-resource-outcomes-and-budget-provenance.md)  
Primary source: `types/row_solver.rs`

## Critical ownership note

opt.semantic.preserve-resource-outcomes-and-budget-provenance owns correction of the current convenience API that collapses cancellation/budget failure into semantic KindMismatch. opt.semantic.row-solver-transaction-journal must preserve the corrected terminal distinctions if opt.semantic.preserve-resource-outcomes-and-budget-provenance lands first, and must not make that correction harder if this ticket lands first.

Transaction optimization is not permission to change error classification.

## Verified state

RecordRowSolver owns next_var, allocated, substitutions, lacks.

`unify` and `solve_many` clone the complete solver; shape solving can allocate fresh vars before later failure.

## Target journal

Checkpoint stores append-state boundaries:
- prior next_var;
- allocated_len;
- lacks_len;
- journal_len.

Per-key substitution old values are logged once.

opt.semantic.row-normalization-and-lacks-index cache/index mutations join the journal later.

## Rollback

Reverse substitution changes, truncate append-only vectors where semantically valid, restore next_var/cache/index state.

Cancellation/BudgetExceeded/semantic rejection all roll back identically in state but remain **distinct outcomes** at the API boundary.

## Tests

Failure after mutation, fresh-var then failure, lacks propagation then failure, multi-equation late failure, cancellation, budget exhaustion, exact state restoration.

Add explicit assertions from opt.semantic.preserve-resource-outcomes-and-budget-provenance that resource terminals never become semantic mismatch.

## Closure

No whole solver clone in ordinary speculative solving; exact state rollback and exact operational/semantic outcome distinction.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.semantic.row-streaming-diff](../open/opt.semantic.row-streaming-diff.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
