# Focused ticket register

These tickets are implementation slices for the semantic-analysis/compiler optimization program. They refine existing optimization umbrella work; they do not replace it.

| Ticket | Priority | Summary | Parent |
|---|---:|---|---|
| [SCO-001](SCO-001-inference-worklist-solver.md) | P0 | Replace inference full-scan fixed point with dirty constraint worklist | OPT-006 |
| [SCO-002](SCO-002-dense-inference-variable-storage.md) | P0 | Store dense inference variables in indexed slots | OPT-006 |
| [SCO-003](SCO-003-relation-context-memoization.md) | P0 | Add query-local completed-result relation memo | OPT-006 |
| [SCO-004](SCO-004-borrowed-relation-views-and-scratch-elision.md) | P0 | Stop cloning canonical type nodes / scratch obligation vectors in relations | OPT-006 |
| [SCO-005](SCO-005-row-solver-transaction-journal.md) | P0 | Replace row solver whole-state trial clones with rollback journal | OPT-006 |
| [SCO-006](SCO-006-row-normalization-and-lacks-index.md) | P0/P1 | Cache row normalization and index lacks constraints | OPT-006 |
| [SCO-007](SCO-007-substitution-and-projection-rewrite-memoization.md) | P1 | Memoize structural rewriting and skip irrelevant subtrees | OPT-006 |
| [SCO-008](SCO-008-type-store-borrowed-interning.md) | P1 | Avoid owned structural key construction on interner hits | OPT-005/006 |
| [SCO-009](SCO-009-type-parameter-history-index.md) | P1 | Replace historical type-parameter arena scan with semantic index | OPT-005/006 |
| [SCO-010](SCO-010-persistent-snapshot-roots.md) | P0/P1 | Eliminate known whole-map snapshot materializations | OPT-005 |
| [SCO-011](SCO-011-incremental-lowering-query-graph.md) | P1 | Make runtime roots/lowering/executable modules reusable products | OPT-016/024 |
| [SCO-012](SCO-012-cross-process-body-proof-persistence.md) | P1/P2 | Safely persist more checked body/proof products | OPT-005/024 |
| [SCO-013](SCO-013-compact-query-id-dependency-graph.md) | P2 | Intern QueryKey to dense QueryId for hot graph storage | OPT-005 |
| [SCO-014](SCO-014-allocation-and-memory-observability.md) | P0 | Add counters/allocation evidence needed to qualify optimizations | OPT-010 |
| [SCO-015](SCO-015-semantic-parallelism-prerequisites.md) | P2 | Prepare deterministic bounded semantic parallelism | OPT-016/023 |

## Dependency graph

```text
SCO-014 instrumentation
   |
   +--> SCO-001 --> SCO-002
   |
   +--> SCO-003 --> SCO-004
   |
   +--> SCO-005 --> SCO-006
   |
   +--> SCO-007
   +--> SCO-008 --> SCO-009
   |
   +--> SCO-010 --> SCO-011 --> SCO-012
                     |
                     +--> SCO-015

SCO-013 should wait for measured graph/key cost.
```

## Implementation discipline

Each ticket is intentionally bounded. Do not opportunistically combine multiple tickets into one unreviewable rewrite unless an implementation dependency proves they cannot be separated. Preserve current correctness tests and add focused counter assertions before deleting old code paths.
