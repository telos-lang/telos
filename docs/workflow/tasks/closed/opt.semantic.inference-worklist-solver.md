---
ticket_code: T0116
---

# opt.semantic.inference-worklist-solver — Replace inference full-scan fixed point with a dirty-constraint worklist

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.compile.inference-and-proof-work](../open/opt.compile.inference-and-proof-work.md)  
Budget siblings: [opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes](opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes.md), [opt.semantic.work-attribution-and-budget-diagnostics](opt.semantic.work-attribution-and-budget-diagnostics.md), [opt.semantic.inference-relation-projection-proof-work](../open/opt.semantic.inference-relation-projection-proof-work.md)  
Primary source: `telos-semantic/src/checker/inference.rs`  
Prerequisite: opt.runtime.allocation-and-memory-observability structural counters.

## Verified source anchors

- InferenceSession stores constraints and `variable_constraint_indices`.
- `add_constraint*` appends without populating that index.
- `propagate_with_control` clones/scans all constraints and broad variable/bound state each round.
- `record_variable_constraint_indices` runs after constraint evaluation.

The current index is therefore not a complete pre-execution scheduler watcher graph.

## Problem

Scheduling cost trends toward:

```text
rounds × (all constraints + all variables + all bound validation)
```

even when only one dependency island changed.

opt.semantic.inference-relation-projection-proof-work identifies this as budgeted repeated work; opt.semantic.inference-worklist-solver defines the concrete scheduler implementation.

## Target

Stable `ConstraintId` + explicit watcher index + de-duplicated dirty queue.

Every constraint is indexed at insertion or deterministic pre-solve indexing.

Every semantic mutation that can change solvability wakes affected watchers.

Queue emptiness defines local fixed point.

## Watcher completeness

Audit all `InferenceTerm` forms plus secondary state:

- direct/nested inference vars;
- projection-dependent residuals;
- row equation dependencies;
- subtype edges;
- lexical proof state if it suppresses constraints.

If secondary dependencies do not map naturally to InferVarId, use separate dirty queues rather than hiding them.

## Mutation helpers

Route semantic changes through helpers:
- type/static bind;
- alias union;
- lower/upper bound add;
- deferred term change;
- subtype edge progress;
- row/projection residual progress.

Only actual change enqueues.

## Budget/resource contract

Do not mint/reset parent resource authority.

Coordinate with opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes:
- CheckerControl/parent QueryBudget semantics remain authoritative.

Coordinate with opt.semantic.work-attribution-and-budget-diagnostics:
- every evaluated/requeued constraint should be attributable as inference work without creating duplicate counters.

Replace round-specific charging only when equivalent hard-work bounds exist. No budget increase.

## Safe migration

1. counters;
2. ConstraintId;
3. complete watcher indexing;
4. worklist alongside legacy full-scan comparison path;
5. mutation wakeups;
6. subtype/row/projection dirty queues;
7. differential tests;
8. remove full constraint clone/scan;
9. remove global representative scans when dirty-variable logic replaces them.

## Correctness hazards

- missed wakeup;
- duplicate wakeup storm;
- alias watcher loss;
- late constraint insertion;
- residual obligation lifecycle;
- deterministic diagnostic ordering;
- cancellation/budget terminal preservation.

## Tests

Independent, chain, diamond, late insertion, alias merge, bounds, row/projection residual wake, cycles, cancellation, budget, differential parity, sparse-island 10/100/1000 unrelated constraints.

## Closure

Unrelated constraint count no longer determines re-evaluation after a local mutation; semantic/resource outcomes remain identical and no budget threshold is raised.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
