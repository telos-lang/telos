# Status

Date: 2026-12-06\
Branch: `feat/const-data`  
Post-Weave campaign (`7c441349ce+`): `SCO-001..011` and `SCO-014` are structurally landed; `SCO-009` (`SCN-018`) is focused-tested in Rank 2 (`rank-02-SCN-018.md`).

## State

**PARTIALLY IMPLEMENTED — residual open tickets are listed below. Focused slices do not close the broader optimization program.**

The Post-Weave work added production implementations and focused evidence. Remaining release qualification is owned by OPT-010; several tickets also retain implementation or focused-evidence work.

## Reconciliation with semantic-analysis-budget-optimization

A sibling plan now exists at `docs/plans/semantic-analysis-budget-optimization/`.

Ownership is:

| Concern | Owner |
|---|---|
| Resource terminal correctness and exact BudgetReport propagation | SBUD-001 |
| QueryBudget authority/scopes/fresh-budget escapes | SBUD-002 |
| Budget work-kind/source/loop attribution | SBUD-003 |
| Loop/CFG fixed-point source replay | SBUD-004/005 |
| Budget-oriented umbrella over inference/relation/projection repetition | SBUD-006 |
| Concrete inference worklist/data structures | SCO-001/002/017 |
| Concrete relation memo/traversal | SCO-003/004 |
| Concrete row transaction/normalization/shape allocation | SCO-005/006/018 |
| Substitution/interner/history | SCO-007/008/009 |
| SemanticDb transaction/snapshot/lowering incrementality | SCO-016/010/011 |
| Structural performance counters/allocation | SCO-014 |
| General release perf qualification | OPT-010 |

Do not create duplicate counters or competing scheduler designs. SCO counters should plug into the attribution infrastructure SBUD-003 defines when available.

## Corrections made in this verification pass

- SCO-014 moved to P0-0 consistently.
- Snapshot “8” reclassified as a hard-coded estimate, not an identified eight-root inventory.
- Row journal rewritten against actual `RecordRowSolver` fields.
- Relation memo narrowed to definitive Proven/Refuted outcomes initially.
- Inference watcher graph separated from post-evaluation `variable_constraint_indices`.
- Semantic parallelism separated from package-DAG scheduling ownership.
- Three additional granular issues added: SCO-016/017/018.
- Budget sibling-plan ownership reconciled.

## Current residual queue

1. `SCO-017`: obtain focused evidence for the already-landed provenance-local merge; release qualification remains with OPT-010.
2. `SCO-016`: remove the remaining conditional scheduler snapshot through the SCN-013 residual slice.
3. `SCO-018`: measure and remove avoidable row-unification temporary storage through the SCN-019 residual slice.
4. `SCO-012`: revisit cross-process proof persistence only after candidate-authority and checked-value availability are established.
5. `SCO-013` and `SCO-015`: retain their measure-first/readiness gates.

`SCO-001..011` and `SCO-014` are structurally landed; `SCO-009` is specifically `CLOSED / FOCUSED_TESTED`. These statuses do not claim release qualification.

## Closure evidence

Every implementation records exact source identity, tests, structural counters, cold-vs-incremental equivalence where relevant, memory/allocation evidence, and matched release timing only when a throughput claim is made.

## 2026-12-06 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records current residual slices. SCO-009's historical binder scan is resolved and focused-tested in Rank 2. SCO-016 remains partial because the scheduler clone remains; SCO-017 needs focused evidence; SCO-012 still requires candidate authority and checked-value availability. SCO-018 row allocation remains open. SCN-009/010 relation and helper reuse are focused-tested, and the remaining deferred work is listed in the ticket register. See the next-wave status and verification matrix for exact ownership and gates. No release benchmark is claimed here.

### Next-wave follow-up review

SCN-024 covers residual persistent-root/entry copy costs, SCN-013 activated only after production caller census; SCN-026 qualifies existing lowering cache. See [26-task register](../semantic-compilation-next-wave/README.md) and [review record](../semantic-compilation-next-wave/verification/plan-review-2026-12-05.md). No compiler tests or measurements performed by this planning batch.
