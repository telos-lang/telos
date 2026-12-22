---
ticket_code: T0108
---

# opt.semantic.row-streaming-diff — Avoid unnecessary row shape temporary allocations

Priority: **P1/P2 row-heavy**  
State: **OPEN — sorted merge exists; temporary allocation reduction remains unqualified**\
Dependencies: 001, 011 resource contract  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.row-solver-transaction-journal](../closed/opt.semantic.row-solver-transaction-journal.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

unify_shape_with_control already uses sorted merge but clones matched equations and unmatched fields into three vectors; Vec::new itself does not allocate, and unmatched materialization is necessary for extensions. Optimize actual temporary cost rather than claim all allocations removable.

## Source anchors

`telos-semantic/src/types/row_solver.rs::unify_shape_with_control/normalize_term/bind_tail`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Measure normalized prefix copies and equation/unmatched allocation. Use borrowed zipper or range/index views to delay materialization, stream equal-key equations only if caller transaction ordering permits, and construct only necessary unmatched extension terms. Preserve deterministic field order, Symbol/String distinction, lacks/occurs, rollback journal and resource terminals. Avoid a second normalization pass unless measured beneficial.

## Invariants and acceptance

Closed equal rows no unmatched allocations (already true when empty; gate additional saved work), wide overlapping and disjoint open rows, occurs/lacks failure and rollback; compare equations/order, steps and actual allocation bytes.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Transactional streaming constraints

[unify_shape_with_control](../../../../telos-semantic/src/types/row_solver.rs) already merges sorted normalized rows; avoid promising a new asymptotic improvement where one exists. Measure common equation copies, unmatched fields actually allocated, normalized row copies and temporary peak bytes. First eliminate redundant cloning of normalized views when lifetimes allow. For common-key pairs, pass borrowed/indexed field references or compact type IDs to equation collector; if solving mutates the same row solver, don't hold invalid borrows or change solve order. A two-pass count/allocate may be worse than push; benchmark before adopting.

Do not solve common equations early if a later mismatch currently determines diagnostic precedence or if caller expects equations to be applied transactionally after successful shape validation. Keep tail-extension construction only for actual unmatched sides; preserve deterministic key ordering and Symbol vs String identity. Journal rollback must restore substitutions/lacks/normalization cache after failure. Charge visited fields/tail traversal per opt.semantic.remaining-budget-coverage, not number of allocations. Differential cases: equal closed, mostly overlapping, open-left/open-right/both-open, conflicting common types, lacks/occurs failures and late budget/cancellation. Count temporary allocated bytes vs old implementation; small rows must not regress materially.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/types/row_solver.rs::unify_shape_with_control normalizes both terms, merges sorted fields and clones equations and unmatched fields. The row solver already journals changes.

Reduce measured temporary copies only with transaction and diagnostic order preserved. Streamed solving must not alter rollback, budget or Symbol/String key identity. No tests or builds were run for this review.
