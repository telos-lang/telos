# SCN-011 — Qualify resource ownership, coverage and GADT/row search

Priority: **P0 correctness / P1 scaling**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001; coordinate 008–010  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SBUD-006-inference-relation-projection-proof-work](../../semantic-analysis-budget-optimization/tickets/SBUD-006-inference-relation-projection-proof-work.md)
- [SBUD-007-coverage-gadt-row-budget-scaling](../../semantic-analysis-budget-optimization/tickets/SBUD-007-coverage-gadt-row-budget-scaling.md)
- [SBUD-012-budget-dimension-ownership-and-enforcement](../../semantic-analysis-budget-optimization/tickets/SBUD-012-budget-dimension-ownership-and-enforcement.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Local algorithm improvements do not prove complete budget coverage; wide coverage/GADT search and structural row work can consume uncharged work. Budget dimensions need explicit authority; do not raise defaults to hide replay.

## Source anchors

`telos-semantic/src/checker/coverage/`; `checker/pattern.rs`; `types/{outcome,row_solver,relation}.rs`; `checker/context.rs`; `generic_evidence.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory every BudgetKind, owner, scope, reset, grant and terminal propagation; inspect authoritative proof/disjointness/relation and row calls for remaining detached control. Bound coverage usefulness/inhabitation and GADT search by real work including width and branching; preserve existing finite-enum residual optimization. Charge row normalize/merge field work, not only outer equations, with periodic cancellation; align counters with SBUD-003. Decide explicitly which budget dimensions are policy vocabulary vs enforced limits.

## Invariants and acceptance

Adversarial wide/deep unions, enum cases, GADT constraints and open rows; tiny caps/cancel produce exact terminal report, not refutation; finite valid ordinary programs converge; document each dimension and regression. No semantic rule weakening.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
