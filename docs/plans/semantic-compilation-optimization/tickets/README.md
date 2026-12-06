# Focused ticket register

These are implementation slices for algorithmic locality, allocation, incremental publication and lowering. Resource-budget correctness/attribution is coordinated with the sibling [semantic-analysis-budget-optimization](../../semantic-analysis-budget-optimization/README.md) workspace.

| Ticket | Priority | Scope | Parent / sibling |
|---|---:|---|---|
| [SCO-001](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-001-inference-worklist-solver.md) | P0 | dirty-constraint inference | OPT-006; SBUD-002/003/006 |
| [SCO-002](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-002-dense-inference-variable-storage.md) | P0 | dense variable state | OPT-006 |
| [SCO-003](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-003-relation-context-memoization.md) | P0 | definitive relation memo | OPT-006; SBUD-006 |
| [SCO-004](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-004-borrowed-relation-views-and-scratch-elision.md) | P0 | relation clone/scratch removal | OPT-006 |
| [SCO-005](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-005-row-solver-transaction-journal.md) | P0 | row rollback journal | OPT-006; preserve SBUD-001 |
| [SCO-006](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-006-row-normalization-and-lacks-index.md) | P0/P1 | row normalization/lacks | OPT-006 |
| [SCO-007](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-007-substitution-and-projection-rewrite-memoization.md) | P1 | relevance-aware rewriting | OPT-006; SBUD-006 |
| [SCO-008](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-008-type-store-borrowed-interning.md) | P1 | interner hit path | OPT-005/006 |
| [SCO-009](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-009-type-parameter-history-index.md) | P1 | historical binder index | OPT-005/006 |
| [SCO-010](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-010-persistent-snapshot-roots.md) | P0/P1 | snapshot root locality | OPT-005 |
| [SCO-011](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-011-incremental-lowering-query-graph.md) | P1 | module lowering reuse | OPT-016/024 |
| [SCO-012](../../../workflow/tasks/open/semantic-compilation-optimization/SCO-012-cross-process-body-proof-persistence.md) | P1/P2 | OpenWorld persistence | OPT-005/024 |
| [SCO-013](../../../workflow/tasks/open/semantic-compilation-optimization/SCO-013-compact-query-id-dependency-graph.md) | P2 | compact query graph | OPT-005 |
| [SCO-014](../../../workflow/tasks/closed/semantic-compilation-optimization/SCO-014-allocation-and-memory-observability.md) | P0-0 | structural/allocation counters | OPT-010; coordinate SBUD-003 |
| [SCO-015](../../../workflow/tasks/open/semantic-compilation-optimization/SCO-015-semantic-parallelism-prerequisites.md) | P2 | compiler-internal parallelism | coordinate OPT-016/023 |
| [SCO-016](../../../workflow/tasks/open/semantic-compilation-optimization/SCO-016-semantic-db-transaction-delta-journal.md) | P1 | transaction membership delta undo | OPT-005 |
| [SCO-017](../../../workflow/tasks/open/semantic-compilation-optimization/SCO-017-inference-provenance-local-merge.md) | P0/P1 | local provenance merge | OPT-006 |
| [SCO-018](../../../workflow/tasks/open/semantic-compilation-optimization/SCO-018-row-unification-streaming-diff.md) | P1 | row shape temporary reduction | OPT-006 |

## Dependency graph

```text
SCO-014 + SBUD-003 attribution contract
  |
  +--> SCO-001 --> SCO-017 --> SCO-002
  |
  +--> SCO-003 --> SCO-004
  |
  +--> SCO-005 --> SCO-018 --> SCO-006
  |
  +--> SCO-007
  +--> SCO-008 --> SCO-009
  |
  +--> SCO-016
  +--> SCO-010 --> SCO-011 --> SCO-012
                     |
                     +--> SCO-015

SCO-013 is measure-first.
```

SBUD-001/002 are resource-correctness/authority work. SCO implementations must preserve them regardless of landing order.

## Discipline

Do not:
- remove inference full-scan fallback before watcher completeness tests;
- cache Blocked/DynamicBoundary/resource relation outcomes;
- add imaginary row union-find state;
- treat snapshot “8” as a root inventory;
- duplicate SBUD QueryBudget telemetry;
- persist OpenWorld values without complete authority;
- parallelize before locality/memory work.

## 2026-12-05 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../../semantic-compilation-next-wave/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. SCO-017 provenance-local merge is present in VarSlot; SCO-016 is partial (scheduler clone remains); SCO-012 requires candidate authority and checked-value availability. Remaining relation scope, binder history, row allocation and deferred tasks map to SCN. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.
