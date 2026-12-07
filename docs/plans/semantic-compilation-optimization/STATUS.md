# Status

Date: 2026-12-06\
Branch: `feat/const-data`  
Post-Weave campaign (`7c441349ce+`): `opt.semantic.inference-worklist-solver..011` and `opt.runtime.allocation-and-memory-observability` are structurally landed; `opt.semantic.type-parameter-history-index` (`opt.semantic.historical-binder-index`) is focused-tested in Rank 2 (`rank-02-opt.semantic.historical-binder-index.md`).

## State

**PARTIALLY IMPLEMENTED — residual open tickets are listed below. Focused slices do not close the broader optimization program.**

The Post-Weave work added production implementations and focused evidence. Remaining release qualification is owned by opt.runtime.observability-and-performance-qualification; several tickets also retain implementation or focused-evidence work.

## Reconciliation with semantic-analysis-budget-optimization

A sibling plan now exists at `docs/plans/semantic-analysis-budget-optimization/`.

Ownership is:

| Concern | Owner |
|---|---|
| Resource terminal correctness and exact BudgetReport propagation | opt.semantic.preserve-resource-outcomes-and-budget-provenance |
| QueryBudget authority/scopes/fresh-budget escapes | opt.semantic.budget-ownership-scopes-and-fresh-budget-escapes |
| Budget work-kind/source/loop attribution | opt.semantic.work-attribution-and-budget-diagnostics |
| Loop/CFG fixed-point source replay | opt.semantic.cfg-worklist-loop-fixed-point-analysis/005 |
| Budget-oriented umbrella over inference/relation/projection repetition | opt.semantic.inference-relation-projection-proof-work |
| Concrete inference worklist/data structures | opt.semantic.inference-worklist-solver/002/017 |
| Concrete relation memo/traversal | opt.semantic.relation-context-memoization/004 |
| Concrete row transaction/normalization/shape allocation | opt.semantic.row-solver-transaction-journal/006/018 |
| Substitution/interner/history | opt.semantic.substitution-and-projection-rewrite-memoization/008/009 |
| SemanticDb transaction/snapshot/lowering incrementality | opt.semantic.semantic-db-transaction-delta-journal/010/011 |
| Structural performance counters/allocation | opt.runtime.allocation-and-memory-observability |
| General release perf qualification | opt.runtime.observability-and-performance-qualification |

Do not create duplicate counters or competing scheduler designs. SCO counters should plug into the attribution infrastructure opt.semantic.work-attribution-and-budget-diagnostics defines when available.

## Corrections made in this verification pass

- opt.runtime.allocation-and-memory-observability moved to P0-0 consistently.
- Snapshot “8” reclassified as a hard-coded estimate, not an identified eight-root inventory.
- Row journal rewritten against actual `RecordRowSolver` fields.
- Relation memo narrowed to definitive Proven/Refuted outcomes initially.
- Inference watcher graph separated from post-evaluation `variable_constraint_indices`.
- Semantic parallelism separated from package-DAG scheduling ownership.
- Three additional granular issues added: opt.semantic.semantic-db-transaction-delta-journal/017/018.
- Budget sibling-plan ownership reconciled.

## Current residual queue

1. `opt.semantic.inference-provenance-local-merge`: obtain focused evidence for the already-landed provenance-local merge; release qualification remains with opt.runtime.observability-and-performance-qualification.
2. `opt.semantic.semantic-db-transaction-delta-journal`: remove the remaining conditional scheduler snapshot through the opt.compile.scheduler-delta-journal residual slice.
3. `opt.semantic.row-unification-streaming-diff`: measure and remove avoidable row-unification temporary storage through the opt.semantic.row-streaming-diff residual slice.
4. `opt.semantic.cross-process-body-proof-persistence`: revisit cross-process proof persistence only after candidate-authority and checked-value availability are established.
5. `opt.semantic.compact-query-id-dependency-graph` and `opt.semantic.parallelism-prerequisites`: retain their measure-first/readiness gates.

`opt.semantic.inference-worklist-solver..011` and `opt.runtime.allocation-and-memory-observability` are structurally landed; `opt.semantic.type-parameter-history-index` is specifically `CLOSED / FOCUSED_TESTED`. These statuses do not claim release qualification.

## Closure evidence

Every implementation records exact source identity, tests, structural counters, cold-vs-incremental equivalence where relevant, memory/allocation evidence, and matched release timing only when a throughput claim is made.

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records current residual slices. opt.semantic.type-parameter-history-index's historical binder scan is resolved and focused-tested in Rank 2. opt.semantic.semantic-db-transaction-delta-journal remains partial because the scheduler clone remains; opt.semantic.inference-provenance-local-merge needs focused evidence; opt.semantic.cross-process-body-proof-persistence still requires candidate authority and checked-value availability. opt.semantic.row-unification-streaming-diff row allocation remains open. opt.semantic.definitive-relation-scope/010 relation and helper reuse are focused-tested, and the remaining deferred work is listed in the ticket register. See the next-wave status and verification matrix for exact ownership and gates. No release benchmark is claimed here.

### Next-wave follow-up review

opt.semantic.retained-session-delta-floor covers residual persistent-root/entry copy costs, opt.compile.scheduler-delta-journal activated only after production caller census; opt.artifact.executable-cache-decision qualifies existing lowering cache. See [26-task register](../semantic-compilation-next-wave/README.md) and [review record](../semantic-compilation-next-wave/verification/plan-review-2026-12-05.md). No compiler tests or measurements performed by this planning batch.
