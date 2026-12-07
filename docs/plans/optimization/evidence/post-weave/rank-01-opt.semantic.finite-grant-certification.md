# Rank 1 — opt.semantic.finite-grant-certification / opt.semantic.finite-grants-and-static-budget-boundary: Atomic Finite Grant Publication

- **Tickets:** [opt.semantic.finite-grant-certification](../../../../workflow/tasks/open/opt.semantic.finite-grant-certification.md), [opt.semantic.finite-grants-and-static-budget-boundary](../../../../workflow/tasks/open/opt.semantic.finite-grants-and-static-budget-boundary.md)
- **Rank result:** Grant-publication correction implemented and focused-tested. opt.semantic.finite-grant-certification remains open pending full probe/final identity, cancellation/retry, and static-fuel certification.

## What Changed

1. **Swapped `(limit, used)` `BudgetReport` bug fixed ([outcome.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/outcome.rs#L166-L176)):**
   - `QueryBudget::checked_grant_steps` previously passed `(self.steps_taken, self.max_steps)` instead of `(self.max_steps, self.steps_taken)` and mutated `activity_epoch` before checking overflow. Now `checked_add` runs first and `self` is untouched on failure.
2. **Transactional finite grant ledger ([context.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/checker/context.rs#L110-L210)):**
   - Changed `CheckerControl::finite_grants` from `BTreeSet<FiniteGrantKey>` to `BTreeMap<FiniteGrantKey, u64>` recording the certified step amount.
   - `grant_finite_iteration_steps` now checks cancellation first, checks `u64::try_from(item_count).checked_mul(steps_per_item)` without mutating state, verifies same-key extent equality (`ExtentMismatch` fails closed), calls `budget.checked_grant_steps(steps)?`, and inserts into `finite_grants` **only after** the budget operation succeeds.
3. **Caller error handling ([statement.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/checker/statement.rs#L299-L325)):**
   - Mapped `FiniteGrantError::Cancelled`, `BudgetExceeded`, and `ExtentMismatch` to their exact `AnalysisStatus` terminals.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-semantic --lib checker::context::checker_control_grant_tests && RUSTFLAGS='' cargo test -p telos-semantic --lib types::outcome
```
Result:
```text
running 2 tests
test checker::context::checker_control_grant_tests::failed_grant_leaves_ledger_and_budget_unchanged_and_rejects_mismatched_extent ... ok
test checker::context::checker_control_grant_tests::finite_grant_is_idempotent_per_instance_and_fails_closed_on_overflow ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 771 filtered out; finished in 0.00s
```
