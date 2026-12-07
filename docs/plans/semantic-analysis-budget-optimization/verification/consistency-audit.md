# Consistency and source-verification audit

Date: 2026-12-03  
Branch: `feat/const-data`

## Source verification boundary

Original SBUD source audit: `101106a3cfcef7a262f364a8bb674a501611ae40`.

The plan was revalidated against `d505ef4f44935d0c05d6db693bd9029f4f41431a`. The branch subsequently advanced to `39ca40ee14ec04ee667f58692b56f1d3bfaa2326` through documentation-only changes in the CLI/SCO planning workspaces.

Git comparison showed no relevant Rust/Telos production-source changes across this interval. The source findings remain current at the commit boundary used to create this planning revision.

## Corrections to the first SBUD draft

### Exact Steps failure semantics

Initial text treated the observed `used:10000` too literally.

Verified correction:

- `charge_step` fails only when usage exceeds max;
- callable query reconstruction emits `used == max`;
- the observed number is normalized, not exact terminal usage.

### Callable terminal propagation

The first plan focused on report loss but understated status loss.

Verified correction:

- expression AnalysisStatus preserves BudgetReport;
- `record_terminal_status` can retain budget/cancel;
- callable finalization does not have complete budget/cancel promotion;
- unsettled publication can turn non-internal operational terminal into Blocked;
- DB then fabricates a Steps report.

opt.semantic.preserve-resource-outcomes-and-budget-provenance now owns full expression → callable → query propagation.

### Flow-state accounting

Initial wording said joins/widening were simply unmetered.

Verified correction:

- structural traversal/cloning is outside parent Steps;
- contract reconciliation invokes an unbounded relation wrapper that creates a separate budget/cancellation token.

opt.semantic.flow-state-work-and-memory-accounting now models both defects.

### Authoritative relation wrappers

The first draft did not isolate production `is_subtype` usage.

Verified correction:

- `is_subtype` creates fresh default control and returns only `.is_proven()`;
- production semantic decisions use it;
- resource/blocked terminals can become boolean false and source-level rejection.

New P0 ticket opt.semantic.bounded-authoritative-relation-calls owns this migration.

### Finite grant behavior

Initial draft treated repeated grants as a policy risk.

Verified correction:

- current finite exact `for` grant is inside `evaluate_step`;
- the callback is replayed by fixed-point analysis;
- repeated grant is a concrete current defect.

opt.semantic.finite-grants-and-static-budget-boundary now requires idempotent site-scoped grants and a non-increasable hard ledger.

### DiagnosticNotes dimension

New verification found `max_diagnostic_notes` configured but not read/charged in production source.

New opt.semantic.budget-dimension-ownership-and-enforcement owns budget-dimension inventory and cleanup.

### CFG capability

Initial opt.semantic.cfg-worklist-loop-fixed-point-analysis could be read as though existing FlowGraph were ready to execute semantic transfers.

Verified correction:

- graph topology is strong;
- nodes do not contain complete reusable transfer/source payload;
- opt.semantic.cfg-worklist-loop-fixed-point-analysis now requires a FlowNodeId-to-transfer/source attachment layer.

### SCO ownership

The first draft duplicated some inference/relation/row algorithm recommendations.

Resolved boundary:

- SBUD owns resource semantics, loop replay, terminal correctness and budget qualification;
- SCO owns concrete solver/data-structure optimization.
- New opt.semantic.inference-provenance-local-merge and opt.semantic.row-unification-streaming-diff are included in SBUD coordination.

## Workspace structure verification

This revision conforms to the recommended `docs/plans/` shape with:

- `README.md`
- `STATUS.md`
- `DECISIONS.md`
- `QUESTIONS.md`
- `analysis/`
- `architecture/`
- `tickets/`
- `verification/`

The workspace intentionally does not create empty probes/scripts/evidence/journal directories.

## Ticket verification

Ticket sequence is contiguous:

~~~text
opt.semantic.preserve-resource-outcomes-and-budget-provenance .. opt.semantic.budget-dimension-ownership-and-enforcement
~~~

P0 correctness tickets are separated from measurement and algorithmic work.

Every ticket states:

- priority/state;
- dependencies/coordination;
- concrete problem/source context;
- implementation direction;
- correctness/resource constraints;
- verification;
- acceptance.

## Planning authority

`docs/plans/` remains research/planning authority only. When implementation is accepted, execution plans should be promoted/linked into the canonical `docs/implementation/` hierarchy.

## Remaining runtime verification

No compiler/test execution was possible from this GitHub-only planning session.

Implementation-time verification must still include:

- Rust/Telos compilation;
- focused unit/integration tests;
- CLI package check using unsplit scanner fixture;
- instrumented semantic traces;
- cold-vs-incremental parity;
- release-mode timing/memory where performance claims are made.


## Post-write verification — 2026-12-03

Committed SBUD deepening/reconciliation was verified at branch head `283f7082e20ba1db3155ef73ad832148a3bac622`.

### Source-equivalence check

Git comparison from the source revalidation snapshot `d505ef4f44935d0c05d6db693bd9029f4f41431a` through the verified head reported:

- six intervening commits at the check boundary;
- **zero non-`docs/` changed files**;
- therefore no Rust/Telos production source drift invalidating the audited source anchors.

### Workspace-shape check

The committed workspace root contains:

~~~text
README.md
STATUS.md
DECISIONS.md
QUESTIONS.md
analysis/
architecture/
tickets/
verification/
~~~

The ticket register contains a contiguous **opt.semantic.preserve-resource-outcomes-and-budget-provenance through opt.semantic.budget-dimension-ownership-and-enforcement** sequence plus its README.

### Relative-link check

A repository-tree-backed Markdown link check was run over **23 SBUD Markdown documents**:

- 4 root documents;
- 3 analysis documents;
- 1 architecture document;
- 2 verification documents;
- ticket README;
- 12 focused tickets.

**Result: 23 documents checked, 0 unresolved relative links.**

### Ownership consistency check

The final plan consistently records:

- opt.semantic.inference-worklist-solver/opt.semantic.inference-provenance-local-merge for inference worklist/provenance locality;
- opt.semantic.relation-context-memoization/opt.semantic.borrowed-relation-views-and-scratch-elision for relation optimization;
- opt.semantic.row-solver-transaction-journal/opt.semantic.row-normalization-and-lacks-index/opt.semantic.row-unification-streaming-diff for row transaction/normalization/shape-temporary optimization;
- opt.semantic.substitution-and-projection-rewrite-memoization for substitution/projection reuse;
- opt.runtime.allocation-and-memory-observability/opt.runtime.observability-and-performance-qualification for broad structural/performance observability;
- opt.semantic.work-attribution-and-budget-diagnostics for query-budget work/source/loop attribution;
- SEMA010 for static guest resource semantics.

No duplicate solver implementation is assigned to SBUD.

### Corrected factual claims rechecked

- `QueryBudget::charge_step` fails only after exceeding the limit; the old `used == limit` callable report is reconstructed.
- flow join/widen contract reconciliation reaches an unbounded fresh-budget relation wrapper.
- production `is_subtype` is lossy and uses fresh control.
- `RecordRowSolver<TypeId>::unify` collapses budget/cancel into `KindMismatch`.
- finite exact iteration grants from inside replayed `evaluate_step`.
- `max_diagnostic_notes` has no verified production enforcement.
- existing FlowGraph is topology, not yet an executable semantic-transfer graph.

These facts are now reflected consistently in the root analysis, source map, architecture contract and focused tickets.
