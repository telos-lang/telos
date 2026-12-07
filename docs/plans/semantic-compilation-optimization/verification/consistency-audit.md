# Consistency and source-verification audit

Date: 2026-12-03  
Branch: `feat/const-data`

## Source verification

Initial production audit: `7633aed0b02751e8645f6ce86c323e309b3857ce`.

Planning/source-equivalence verification reached parent planning head `13e506349b56f29be342d47864d6dc4cf85e6abe`. The deepening commit `c4a9498eea37fbfab478afa6788c94e05dc7827f` modifies only this documentation workspace.

GitHub comparison from the production audit revision through `c4a9498…` reports **zero non-`docs/` files changed**. Production Rust/Telos source is unchanged, so source anchors remain current at this verification boundary.

## Corrections from the first SCO draft

### Instrumentation order

opt.runtime.allocation-and-memory-observability is P0-0 everywhere and precedes structural optimization claims.

### Snapshot attribution

The hard-coded `snapshot_full_map_materializations += 8` is a coarse observational estimate, not an identified inventory of eight roots. opt.semantic.persistent-snapshot-roots now requires actual named materialization-site attribution before representation migration.

### Row journal structure

Current `RecordRowSolver` owns `next_var`, `allocated`, `substitutions`, and `lacks`. Generic union-find parent/rank guidance was removed.

### Relation memo

Initial result memoization stores definitive `Proven` and `Refuted` outcomes only. `Blocked`, `DynamicBoundary`, cancellation, budget exhaustion, and internal failure remain uncached.

### Inference watcher graph

Current `variable_constraint_indices` is populated after constraint evaluation. opt.semantic.inference-worklist-solver now requires watcher registration at insertion or an explicit complete pre-solve indexing pass.

### Parallelism ownership

opt.semantic.parallelism-prerequisites is compiler-internal semantic/lowering parallelism. opt.compile.package-dag-bounded-parallel-scheduler remains package-DAG scheduling; the two coordinate worker budgets but do not duplicate ownership.

## Additional issues isolated during verification

- **opt.semantic.semantic-db-transaction-delta-journal** — `SemanticDbUndoJournal::new` clones the scheduler and `dirty_current` at transaction start.
- **opt.semantic.inference-provenance-local-merge** — inference variable union rebuilds complete `bound_origins` and `bound_roles` maps even when only one representative changes.
- **opt.semantic.row-unification-streaming-diff** — row shape unification allocates `field_equations`, `only_left`, and `only_right` proportional temporary vectors.

These findings raised the focused ticket count from 15 to 18.

## Reconciliation with semantic-analysis-budget-optimization

A concurrent documentation commit added `docs/plans/semantic-analysis-budget-optimization/`. No production source changed, but planning ownership required reconciliation.

Resolved boundary:

- **opt.semantic.preserve-resource-outcomes-and-budget-provenance** — resource outcome correctness and exact BudgetReport provenance.
- **opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes** — budget authority/scope and fresh-budget escape control.
- **opt.semantic.work-attribution-and-budget-diagnostics** — QueryBudget work-kind/source/loop attribution.
- **opt.semantic.cfg-worklist-loop-fixed-point-analysis/005** — loop/CFG fixed-point replay and probe-local semantic reuse.
- **opt.semantic.inference-relation-projection-proof-work** — budget-oriented umbrella for inference/relation/projection/proof repetition.
- **opt.semantic.inference-worklist-solver/002/017** — concrete inference scheduling/state/provenance implementation.
- **opt.semantic.relation-context-memoization/004** — concrete relation memo/traversal implementation.
- **opt.semantic.row-solver-transaction-journal/006/018** — concrete row transaction/normalization/shape-allocation implementation, preserving opt.semantic.preserve-resource-outcomes-and-budget-provenance terminal semantics.
- **opt.runtime.allocation-and-memory-observability** — structural/allocation counters only; it does not duplicate opt.semantic.work-attribution-and-budget-diagnostics QueryBudget attribution.

## Post-write structural verification

Repository checks after `c4a9498…` confirmed:

- workspace root contains `README.md`, `STATUS.md`, `DECISIONS.md`, `QUESTIONS.md`, `analysis/`, `architecture/`, `tickets/`, and `verification/`;
- the ticket directory contains a contiguous `opt.semantic.inference-worklist-solver` through `opt.semantic.row-unification-streaming-diff` sequence;
- focused ticket count is exactly **18**;
- rewritten tickets contain no obsolete `StableBlocked` memo design;
- row tickets no longer describe nonexistent row union-find parent/rank state;
- opt.semantic.persistent-snapshot-roots consistently treats “8” as an estimate requiring attribution;
- production-source comparison remains clean.

## Relative-link verification

A repository-tree-backed Markdown link check was run over:

- 8 workspace-level/support documents;
- opt.semantic.inference-worklist-solver through opt.semantic.type-store-borrowed-interning;
- opt.semantic.type-parameter-history-index through opt.semantic.semantic-db-transaction-delta-journal;
- opt.semantic.inference-provenance-local-merge, opt.semantic.row-unification-streaming-diff, the ticket register, and the consistency audit.

**Result: 28 documents checked, 0 unresolved relative links.**

The final opt.runtime.allocation-and-memory-observability revision adds only already-verified links to opt.runtime.observability-and-performance-qualification and opt.semantic.work-attribution-and-budget-diagnostics.

## Ticket-shape verification

Every SCO ticket now has:

- priority;
- state;
- source ownership/anchors;
- implementation direction;
- correctness constraints;
- verification/tests;
- closure/acceptance criteria.

opt.runtime.allocation-and-memory-observability was the only outlier in the first structural pass; it was corrected to include explicit primary sources and instrumentation verification tests.

## Parent mapping

- inference/relation/row/rewrite -> opt.compile.inference-and-proof-work;
- DB/snapshot -> opt.compile.incremental-query-locality;
- measurement -> opt.runtime.observability-and-performance-qualification;
- lowering/package-owned reuse -> opt.compile.package-build-scheduling-and-incrementality/024;
- semantic parallelism coordinates opt.compile.package-build-scheduling-and-incrementality/023.

## Remaining implementation-time verification

This audit is static/source-grounded planning verification. It does not replace:

- Rust/Telos compilation;
- unit/integration/package tests;
- release-mode profiling;
- allocation profiling;
- cold-vs-incremental semantic/artifact parity;
- parser/HTTP/Ecom qualification.

Those remain explicit ticket closure gates.
