# SCN-019 — Avoid unnecessary row shape temporary allocations

Priority: **P1/P2 row-heavy**  
State: **PLANNED / not implemented by this program**  
Dependencies: 001, 011 resource contract  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-018-row-unification-streaming-diff](../../semantic-compilation-optimization/tickets/SCO-018-row-unification-streaming-diff.md)
- [SCO-005-row-solver-transaction-journal](../../semantic-compilation-optimization/tickets/SCO-005-row-solver-transaction-journal.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

unify_shape_with_control already uses sorted merge but clones matched equations and unmatched fields into three vectors; Vec::new itself does not allocate, and unmatched materialization is necessary for extensions. Optimize actual temporary cost rather than claim all allocations removable.

## Source anchors

`telos-semantic/src/types/row_solver.rs::unify_shape_with_control/normalize_term/bind_tail`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Measure normalized prefix copies and equation/unmatched allocation. Use borrowed zipper or range/index views to delay materialization, stream equal-key equations only if caller transaction ordering permits, and construct only necessary unmatched extension terms. Preserve deterministic field order, Symbol/String distinction, lacks/occurs, rollback journal and resource terminals. Avoid a second normalization pass unless measured beneficial.

## Invariants and acceptance

Closed equal rows no unmatched allocations (already true when empty; gate additional saved work), wide overlapping and disjoint open rows, occurs/lacks failure and rollback; compare equations/order, steps and actual allocation bytes.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
