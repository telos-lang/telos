# Consistency and source-verification audit

Date: 2026-12-03  
Branch: `feat/const-data`

## Source verification

Initial production audit: `7633aed0b02751e8645f6ce86c323e309b3857ce`.

Planning/source-equivalence verification reached `13e506349b56f29be342d47864d6dc4cf85e6abe`.

All intervening changed files are under `docs/`. Production Rust/Telos source is unchanged, so source anchors remain current.

## Corrections from the first SCO draft

### Instrumentation order
SCO-014 is P0-0 everywhere.

### Snapshot attribution
The hard-coded `+= 8` is a coarse estimate, not an identified eight-root inventory.

### Row journal structure
Current RecordRowSolver has next_var/allocated/substitutions/lacks; union-find parent/rank guidance was removed.

### Relation memo
Initial cache stores definitive Proven/Refuted only. Blocked/DynamicBoundary/resource/internal terminals remain non-cached.

### Inference watcher graph
Current variable_constraint_indices is populated after evaluation; SCO-001 now requires explicit insertion/pre-solve watcher indexing.

### Parallelism ownership
SCO-015 is compiler-internal; OPT-023 is package-DAG scheduling.

## Additional issues isolated

- SCO-016: scheduler + dirty_current transaction snapshots.
- SCO-017: global bound provenance rebuild on alias union.
- SCO-018: row shape proportional temporary vectors.

## Reconciliation with concurrent semantic-budget plan

A concurrent documentation commit added `docs/plans/semantic-analysis-budget-optimization/`.

No production source changed, but planning ownership needed reconciliation.

Resolved boundary:

- SBUD-001: resource outcome correctness/provenance.
- SBUD-002: budget authority/scope.
- SBUD-003: QueryBudget work-kind/source attribution.
- SBUD-004/005: loop/CFG replay and probe reuse.
- SBUD-006: budget-oriented umbrella for inference/relation/projection repetition.
- SCO-001/002/017: concrete inference scheduler/state/provenance implementation.
- SCO-003/004: concrete relation memo/traversal.
- SCO-005/006/018: row performance mechanics; must preserve SBUD-001 outcome semantics.
- SCO-014: structural/allocation counters only; no duplicate QueryBudget attribution.

## Parent mapping

- inference/relation/row/rewrite -> OPT-006;
- DB/snapshot -> OPT-005;
- measurement -> OPT-010;
- lowering/package-owned reuse -> OPT-016/024;
- semantic parallelism coordinates OPT-016/023.

## Remaining implementation-time verification

Static planning verification does not replace compilation/tests, release profiling, allocation evidence, cold/incremental parity, or parser/HTTP/Ecom package qualification.
