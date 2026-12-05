# SCO-005 — Replace row-solver clone-and-commit with a delta rollback journal

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending OPT-010)**  
Parent: [OPT-006](../../optimization/tickets/OPT-006-compiler-inference-and-proof-work.md)  
Resource correctness sibling: [SBUD-001](../../semantic-analysis-budget-optimization/tickets/SBUD-001-preserve-resource-outcomes-and-budget-provenance.md)  
Primary source: `types/row_solver.rs`

## Critical ownership note

SBUD-001 owns correction of the current convenience API that collapses cancellation/budget failure into semantic KindMismatch. SCO-005 must preserve the corrected terminal distinctions if SBUD-001 lands first, and must not make that correction harder if this ticket lands first.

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

SCO-006 cache/index mutations join the journal later.

## Rollback

Reverse substitution changes, truncate append-only vectors where semantically valid, restore next_var/cache/index state.

Cancellation/BudgetExceeded/semantic rejection all roll back identically in state but remain **distinct outcomes** at the API boundary.

## Tests

Failure after mutation, fresh-var then failure, lacks propagation then failure, multi-equation late failure, cancellation, budget exhaustion, exact state restoration.

Add explicit assertions from SBUD-001 that resource terminals never become semantic mismatch.

## Closure

No whole solver clone in ordinary speculative solving; exact state rollback and exact operational/semantic outcome distinction.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [SCN-019](../../semantic-compilation-next-wave/tickets/SCN-019-row-streaming-diff.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.
