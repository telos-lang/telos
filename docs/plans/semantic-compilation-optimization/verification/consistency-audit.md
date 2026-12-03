# Consistency and source-verification audit

Date: 2026-12-03  
Branch: `feat/const-data`

## Source verification

Initial production audit: `7633aed0b02751e8645f6ce86c323e309b3857ce`.

Planning/source-equivalence verification reached parent planning head `13e506349b56f29be342d47864d6dc4cf85e6abe`. The deepening commit `c4a9498eea37fbfab478afa6788c94e05dc7827f` modifies only this documentation workspace.

GitHub comparison from the production audit revision through `c4a9498…` reports **zero non-`docs/` files changed**. Production Rust/Telos source is unchanged, so source anchors remain current at this verification boundary.

## Corrections from the first SCO draft

### Instrumentation order

SCO-014 is P0-0 everywhere and precedes structural optimization claims.

### Snapshot attribution

The hard-coded `snapshot_full_map_materializations += 8` is a coarse observational estimate, not an identified inventory of eight roots. SCO-010 now requires actual named materialization-site attribution before representation migration.

### Row journal structure

Current `RecordRowSolver` owns `next_var`, `allocated`, `substitutions`, and `lacks`. Generic union-find parent/rank guidance was removed.

### Relation memo

Initial result memoization stores definitive `Proven` and `Refuted` outcomes only. `Blocked`, `DynamicBoundary`, cancellation, budget exhaustion, and internal failure remain uncached.

### Inference watcher graph

Current `variable_constraint_indices` is populated after constraint evaluation. SCO-001 now requires watcher registration at insertion or an explicit complete pre-solve indexing pass.

### Parallelism ownership

SCO-015 is compiler-internal semantic/lowering parallelism. OPT-023 remains package-DAG scheduling; the two coordinate worker budgets but do not duplicate ownership.

## Additional issues isolated during verification

- **SCO-016** — `SemanticDbUndoJournal::new` clones the scheduler and `dirty_current` at transaction start.
- **SCO-017** — inference variable union rebuilds complete `bound_origins` and `bound_roles` maps even when only one representative changes.
- **SCO-018** — row shape unification allocates `field_equations`, `only_left`, and `only_right` proportional temporary vectors.

These findings raised the focused ticket count from 15 to 18.

## Reconciliation with semantic-analysis-budget-optimization

A concurrent documentation commit added `docs/plans/semantic-analysis-budget-optimization/`. No production source changed, but planning ownership required reconciliation.

Resolved boundary:

- **SBUD-001** — resource outcome correctness and exact BudgetReport provenance.
- **SBUD-002** — budget authority/scope and fresh-budget escape control.
- **SBUD-003** — QueryBudget work-kind/source/loop attribution.
- **SBUD-004/005** — loop/CFG fixed-point replay and probe-local semantic reuse.
- **SBUD-006** — budget-oriented umbrella for inference/relation/projection/proof repetition.
- **SCO-001/002/017** — concrete inference scheduling/state/provenance implementation.
- **SCO-003/004** — concrete relation memo/traversal implementation.
- **SCO-005/006/018** — concrete row transaction/normalization/shape-allocation implementation, preserving SBUD-001 terminal semantics.
- **SCO-014** — structural/allocation counters only; it does not duplicate SBUD-003 QueryBudget attribution.

## Post-write structural verification

Repository checks after `c4a9498…` confirmed:

- workspace root contains `README.md`, `STATUS.md`, `DECISIONS.md`, `QUESTIONS.md`, `analysis/`, `architecture/`, `tickets/`, and `verification/`;
- the ticket directory contains a contiguous `SCO-001` through `SCO-018` sequence;
- focused ticket count is exactly **18**;
- rewritten tickets contain no obsolete `StableBlocked` memo design;
- row tickets no longer describe nonexistent row union-find parent/rank state;
- SCO-010 consistently treats “8” as an estimate requiring attribution;
- production-source comparison remains clean.

## Relative-link verification

A repository-tree-backed Markdown link check was run over:

- 8 workspace-level/support documents;
- SCO-001 through SCO-008;
- SCO-009 through SCO-016;
- SCO-017, SCO-018, the ticket register, and the consistency audit.

**Result: 28 documents checked, 0 unresolved relative links.**

The final SCO-014 revision adds only already-verified links to OPT-010 and SBUD-003.

## Ticket-shape verification

Every SCO ticket now has:

- priority;
- state;
- source ownership/anchors;
- implementation direction;
- correctness constraints;
- verification/tests;
- closure/acceptance criteria.

SCO-014 was the only outlier in the first structural pass; it was corrected to include explicit primary sources and instrumentation verification tests.

## Parent mapping

- inference/relation/row/rewrite -> OPT-006;
- DB/snapshot -> OPT-005;
- measurement -> OPT-010;
- lowering/package-owned reuse -> OPT-016/024;
- semantic parallelism coordinates OPT-016/023.

## Remaining implementation-time verification

This audit is static/source-grounded planning verification. It does not replace:

- Rust/Telos compilation;
- unit/integration/package tests;
- release-mode profiling;
- allocation profiling;
- cold-vs-incremental semantic/artifact parity;
- parser/HTTP/Ecom qualification.

Those remain explicit ticket closure gates.
