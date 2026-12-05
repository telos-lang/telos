# Status

Date: 2026-12-03  
Branch: `feat/const-data`  
Production-source audit revision: `7633aed0b02751e8645f6ce86c323e309b3857ce`  
Source-equivalence verified through planning head: `13e506349b56f29be342d47864d6dc4cf85e6abe`

## State

**PARTIALLY IMPLEMENTED — see current reconciliation.**

GitHub comparison confirms no production-source changes between the source audit and this verification head. Concurrent planning work added/updated documentation only.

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

## Immediate queue

1. SBUD-001/003 and SCO-014 can proceed in coordinated fashion: resource correctness/attribution + structural counters.
2. SCO-001.
3. SCO-017.
4. SCO-002.
5. SCO-003/004.
6. SCO-005/018/006.
7. SCO-016/010.
8. SCO-007/008/009 and SCO-011 according to profile evidence.
9. SCO-012 only after authority audit.
10. SCO-013/015 only after measurement/readiness gates.

## Closure evidence

Every implementation records exact source identity, tests, structural counters, cold-vs-incremental equivalence where relevant, memory/allocation evidence, and matched release timing only when a throughput claim is made.

## 2026-12-05 — next-wave reconciliation (supersedes historical planning-state descriptions)

The [semantic compilation next-wave program](../semantic-compilation-next-wave/README.md) records the residual tasks at audit baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. SCO-017 provenance-local merge is present in VarSlot; SCO-016 is partial (scheduler clone remains); SCO-012 requires candidate authority and checked-value availability. Remaining relation scope, binder history, row allocation and deferred tasks map to SCN. Historical findings and evidence below/above retain their original date and scope; neither historical OPEN nor CLOSED labels alone establish current acceptance. See the next-wave status and verification matrix for exact ownership and gates. No fresh release benchmark or production implementation is claimed by this documentation update.

### Next-wave follow-up review

SCN-024 covers residual persistent-root/entry copy costs, SCN-013 activated only after production caller census; SCN-026 qualifies existing lowering cache. See [26-task register](../semantic-compilation-next-wave/README.md) and [review record](../semantic-compilation-next-wave/verification/plan-review-2026-12-05.md). No compiler tests or measurements performed by this planning batch.
