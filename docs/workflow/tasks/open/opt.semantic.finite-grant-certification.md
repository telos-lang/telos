---
ticket_code: T0101
---

# opt.semantic.finite-grant-certification — Finish finite iteration grant and static budget boundary

Priority: **P0 correctness**  
State: **OPEN**
Dependencies: 001, 011; coordinate 008  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

2026-12-06 reconciliation: the [rank 1 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-01-opt.semantic.finite-grant-certification.md) verifies transactional grant publication and focused failure/idempotence cases. The ticket still requires full probe/final identity, cancellation/retry, and unchanged static-fuel certification; keep it open.

## Existing ownership / references

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

FiniteGrantKey and shared idempotent grant ledger are already implemented. The current implementation records successful grants after checked budget mutation and rejects conflicting step amounts. Remaining work is certification of all paths and ownership. Static guest execution fuel is a separate authority.

## Source anchors

`telos-semantic/src/checker/context.rs::grant_finite_iteration_steps`; `checker/statement.rs`; `types/outcome.rs`; `static_eval/machine.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Verify grant identity across probes, nested iteration paths, callable identity and final pass; ensure ledger insertion and quota mutation atomic on failure. Inventory grant_steps callers and eliminate detached or duplicate authority. Decide same-key different-extent handling explicitly (fail closed or exact certified identity). Preserve static evaluator logical fuel/allocation replay; do not transfer semantic memo accounting to guest evaluation.

## Invariants and acceptance

Repeated/nested probe grant once, distinct extent/path separate or rejected, overflow and failed grant leaves no false success, cancel/retry semantics explicit, static fuel replay unchanged. Close opt.semantic.finite-grant-certification only with full criteria.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Historical failure ordering and repair

At the historical audit revision [context.rs](../../../../telos-semantic/src/checker/context.rs) `CheckerControl::grant_finite_iteration_steps` performs checked multiplication, inserts FiniteGrantKey into the shared set, then calls checked_grant_steps. If the second operation errors, the entry remains and retry reports Ok(false). The existing key contains callable, ExpressionId and static_iteration_path, but not extent/amount. Verify expression identity is stable across probe and final pass; do not assume it.

Proposed sequence: check cancellation; validate extent conversion/multiplication and root/local allowance; look up exact key and certified amount (same identity but different amount is an explicit inconsistency); apply checked quota update transactionally; insert successful grant record only after success, with no reentrant operation between check and insert. If ledger allocation is fallible under resource policy, reserve/charge before committing quota or roll back on failure. Keep failure leaves ledger and quota unchanged. Inspect `QueryBudget::checked_grant_steps` itself for mutation-before-error. Replace unrestricted grant_steps call sites or document their legitimate authority.

Separate hard root consumption cap from authorized per-finite-instance allowance; don't silently let nested grants create unbounded root policy. This is a policy decision requiring opt.semantic.remaining-budget-coverage agreement, not license to change normative static semantics. Static interpreter fuel/allocation logical replay remains separate. Tests: multiplication overflow, cumulative cap overflow after valid multiplication, retry after failure, duplicate same amount, mismatched amount, nested distinct paths, probe/final identity, cancellation and distinct callables. Assert exact max_steps and ledger state before/after failed grants.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Grant publication checks cancellation, arithmetic, extent and budget before inserting the ledger entry. Focused failure and retry tests are present. Full probe/final identity and static-fuel certification remain separate.

Source anchors: `telos-semantic/src/checker/context.rs::grant_finite_iteration_steps, failed_grant_leaves_ledger_and_budget_unchanged_and_rejects_mismatched_extent`; `telos-semantic/src/checker/statement.rs`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.
