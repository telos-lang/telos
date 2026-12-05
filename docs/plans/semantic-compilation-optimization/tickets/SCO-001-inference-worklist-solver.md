# SCO-001 — Replace inference full-scan fixed point with a dirty-constraint worklist

Priority: **P0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending OPT-010)**  
Parent: [OPT-006](../../optimization/tickets/OPT-006-compiler-inference-and-proof-work.md)  
Budget siblings: [SBUD-002](../../semantic-analysis-budget-optimization/tickets/SBUD-002-budget-ownership-scopes-and-fresh-budget-escapes.md), [SBUD-003](../../semantic-analysis-budget-optimization/tickets/SBUD-003-semantic-work-attribution-and-budget-diagnostics.md), [SBUD-006](../../semantic-analysis-budget-optimization/tickets/SBUD-006-inference-relation-projection-proof-work.md)  
Primary source: `telos-semantic/src/checker/inference.rs`  
Prerequisite: SCO-014 structural counters.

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

SBUD-006 identifies this as budgeted repeated work; SCO-001 defines the concrete scheduler implementation.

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

Coordinate with SBUD-002:
- CheckerControl/parent QueryBudget semantics remain authoritative.

Coordinate with SBUD-003:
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
