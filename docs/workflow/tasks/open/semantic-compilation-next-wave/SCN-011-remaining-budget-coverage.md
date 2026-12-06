# SCN-011 — Qualify resource ownership, coverage and GADT/row search

Priority: **P0 correctness / P1 scaling**  
State: **OPEN — resource ownership and GADT/row coverage qualification remains**\
Dependencies: 001; coordinate 008–010  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SBUD-006-inference-relation-projection-proof-work](../semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md)
- [SBUD-007-coverage-gadt-row-budget-scaling](../semantic-analysis-budget-optimization/SBUD-007-coverage-gadt-row-budget-scaling.md)
- [SBUD-012-budget-dimension-ownership-and-enforcement](../semantic-analysis-budget-optimization/SBUD-012-budget-dimension-ownership-and-enforcement.md)

[Program](../../../../plans/semantic-compilation-next-wave/README.md) · [Verification](../../../../plans/semantic-compilation-next-wave/verification/README.md) · [ARTF003 canonical program](../../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Local algorithm improvements do not prove complete budget coverage; wide coverage/GADT search and structural row work can consume uncharged work. Budget dimensions need explicit authority; do not raise defaults to hide replay.

## Source anchors

`telos-semantic/src/checker/coverage/`; `checker/pattern.rs`; `types/{outcome,row_solver,relation}.rs`; `checker/context.rs`; `generic_evidence.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory every BudgetKind, owner, scope, reset, grant and terminal propagation; inspect authoritative proof/disjointness/relation and row calls for remaining detached control. Bound coverage usefulness/inhabitation and GADT search by real work including width and branching; preserve existing finite-enum residual optimization. Charge row normalize/merge field work, not only outer equations, with periodic cancellation; align counters with SBUD-003. Decide explicitly which budget dimensions are policy vocabulary vs enforced limits.

## Invariants and acceptance

Adversarial wide/deep unions, enum cases, GADT constraints and open rows; tiny caps/cancel produce exact terminal report, not refutation; finite valid ordinary programs converge; document each dimension and regression. No semantic rule weakening.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../../../plans/semantic-compilation-next-wave/STATUS.md). Do not mark measured closure without matched release evidence.

## Resource audit deliverables

Read [db/budget.rs](../../../../../telos-semantic/src/db/budget.rs), [types/outcome.rs](../../../../../telos-semantic/src/types/outcome.rs), and coverage domain/usefulness/inhabitation modules under [coverage](../../../../../telos-semantic/src/checker/coverage). Produce a per-dimension table: owner, root limit, local limit, reset/grant entry points, charged unit, propagation path, terminal mapping, cancellation checkpoints, tests. A dimension that is merely report vocabulary must not be advertised as enforced. Inventory `CheckerControl::default`, `QueryBudget::default`, unbounded boolean helpers and control-free relation/normalization calls in authoritative semantic and compiler-proof paths (including attribute forwarding). A default in a test or standalone non-authoritative wrapper is not automatically a defect.

For coverage, count matrix rows/columns, specialization branches and inhabitation proof visits; use memo only for definitive results under exact generic evidence, row/enum world and candidate authority. Preserve guard behavior and explicit unknown vs refuted. For row operations charge merge/normalization/occurs/lacks work proportional to visited fields and tails, not merely relation entry. Use shared control in all nested proofs. Do not change user-facing semantic acceptance by lowering search precision to fit limits.

Deliver patches grouped by terminal propagation, fresh-authority removal, and work charging; isolate each with tiny-limit/cancellation tests. Distinguish true exhaustion from operational error or language mismatch, retain exact BudgetReport fields. Scale fixture width/depth independently; no blanket quota increase. Record remaining intentionally unbounded standalone APIs and why they are non-authoritative.
