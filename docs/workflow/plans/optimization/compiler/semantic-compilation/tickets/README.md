# Focused ticket register

Lifecycle follows the linked canonical ticket. Verification and result labels apply only to the scope recorded there.

These are implementation slices for algorithmic locality, allocation, incremental publication and lowering. Resource-budget correctness/attribution is coordinated with the sibling [semantic-analysis-budget-optimization](../../../semantic/analysis-budget/README.md) workspace.

| Ticket | Priority | Scope | Parent / sibling | Lifecycle |
|---|---:|---|---|---|
| [opt.semantic.inference-worklist-solver](../../../../../tasks/closed/opt.semantic.inference-worklist-solver.md) | P0 | dirty-constraint inference | opt.compile.inference-and-proof-work; opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes/003/006 | CLOSED |
| [opt.semantic.dense-inference-variable-storage](../../../../../tasks/closed/opt.semantic.dense-inference-variable-storage.md) | P0 | dense variable state | opt.compile.inference-and-proof-work | CLOSED |
| [opt.semantic.relation-context-memoization](../../../../../tasks/closed/opt.semantic.relation-context-memoization.md) | P0 | definitive relation memo | opt.compile.inference-and-proof-work; opt.semantic.inference-relation-projection-proof-work | CLOSED |
| [opt.semantic.borrowed-relation-views-and-scratch-elision](../../../../../tasks/closed/opt.semantic.borrowed-relation-views-and-scratch-elision.md) | P0 | relation clone/scratch removal | opt.compile.inference-and-proof-work | CLOSED |
| [opt.semantic.row-solver-transaction-journal](../../../../../tasks/closed/opt.semantic.row-solver-transaction-journal.md) | P0 | row rollback journal | opt.compile.inference-and-proof-work; preserve opt.semantic.preserve-resource-outcomes-and-budget-provenance | CLOSED |
| [opt.semantic.row-normalization-and-lacks-index](../../../../../tasks/closed/opt.semantic.row-normalization-and-lacks-index.md) | P0/P1 | row normalization/lacks | opt.compile.inference-and-proof-work | CLOSED |
| [opt.semantic.substitution-and-projection-rewrite-memoization](../../../../../tasks/closed/opt.semantic.substitution-and-projection-rewrite-memoization.md) | P1 | relevance-aware rewriting | opt.compile.inference-and-proof-work; opt.semantic.inference-relation-projection-proof-work | CLOSED |
| [opt.semantic.type-store-borrowed-interning](../../../../../tasks/closed/opt.semantic.type-store-borrowed-interning.md) | P1 | interner hit path | opt.compile.incremental-query-locality/006 | CLOSED |
| [opt.semantic.type-parameter-history-index](../../../../../tasks/closed/opt.semantic.type-parameter-history-index.md) | P1 | historical binder index | opt.compile.incremental-query-locality/006 | CLOSED |
| [opt.semantic.persistent-snapshot-roots](../../../../../tasks/closed/opt.semantic.persistent-snapshot-roots.md) | P0/P1 | snapshot root locality | opt.compile.incremental-query-locality | CLOSED |
| [opt.semantic.incremental-lowering-query-graph](../../../../../tasks/closed/opt.semantic.incremental-lowering-query-graph.md) | P1 | module lowering reuse | opt.compile.package-build-scheduling-and-incrementality/024 | CLOSED |
| [opt.semantic.cross-process-body-proof-persistence](../../../../../tasks/open/opt.semantic.cross-process-body-proof-persistence.md) | P1/P2 | OpenWorld persistence | opt.compile.incremental-query-locality/024 | OPEN |
| [opt.semantic.compact-query-id-dependency-graph](../../../../../tasks/open/opt.semantic.compact-query-id-dependency-graph.md) | P2 | compact query graph | opt.compile.incremental-query-locality | OPEN |
| [opt.runtime.allocation-and-memory-observability](../../../../../tasks/closed/opt.runtime.allocation-and-memory-observability.md) | P0-0 | structural/allocation counters | opt.runtime.observability-and-performance-qualification; coordinate opt.semantic.work-attribution-and-budget-diagnostics | CLOSED |
| [opt.semantic.parallelism-prerequisites](../../../../../tasks/planned/opt.semantic.parallelism-prerequisites.md) | P2 | compiler-internal parallelism | coordinate opt.compile.package-build-scheduling-and-incrementality/023 | PLANNED |
| [opt.semantic.semantic-db-transaction-delta-journal](../../../../../tasks/open/opt.semantic.semantic-db-transaction-delta-journal.md) | P1 | transaction membership delta undo | opt.compile.incremental-query-locality | OPEN |
| [opt.semantic.inference-provenance-local-merge](../../../../../tasks/open/opt.semantic.inference-provenance-local-merge.md) | P0/P1 | local provenance merge | opt.compile.inference-and-proof-work | OPEN |
| [opt.semantic.row-streaming-diff](../../../../../tasks/open/opt.semantic.row-streaming-diff.md) | P1 | row shape temporary reduction | opt.compile.inference-and-proof-work | OPEN |

## Dependency graph

```text
opt.runtime.allocation-and-memory-observability + opt.semantic.work-attribution-and-budget-diagnostics attribution contract
  |
  +--> opt.semantic.inference-worklist-solver --> opt.semantic.inference-provenance-local-merge --> opt.semantic.dense-inference-variable-storage
  |
  +--> opt.semantic.relation-context-memoization --> opt.semantic.borrowed-relation-views-and-scratch-elision
  |
  +--> opt.semantic.row-solver-transaction-journal --> opt.semantic.row-streaming-diff --> opt.semantic.row-normalization-and-lacks-index
  |
  +--> opt.semantic.substitution-and-projection-rewrite-memoization
  +--> opt.semantic.type-store-borrowed-interning --> opt.semantic.type-parameter-history-index
  |
  +--> opt.semantic.semantic-db-transaction-delta-journal
  +--> opt.semantic.persistent-snapshot-roots --> opt.semantic.incremental-lowering-query-graph --> opt.semantic.cross-process-body-proof-persistence
                     |
                     +--> opt.semantic.parallelism-prerequisites

opt.semantic.compact-query-id-dependency-graph is measure-first.
```

opt.semantic.preserve-resource-outcomes-and-budget-provenance/002 are resource-correctness/authority work. SCO implementations must preserve them regardless of landing order.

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

The [semantic compilation next-wave program](../../coordination/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. opt.semantic.inference-provenance-local-merge provenance-local merge is present in VarSlot; opt.semantic.semantic-db-transaction-delta-journal is partial (scheduler clone remains); opt.semantic.cross-process-body-proof-persistence requires candidate authority and checked-value availability. Remaining relation scope, binder history, row allocation and deferred tasks map to SCN. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.
