# Semantic compilation — next-wave execution plan

**Branch:** feat/const-data. **Audit baseline:** ac98856b7b1c165fda97ef09ab5ff5b4956957be, 2026-12-05. Previous detailed source audit bdbd41e6971d69eb4d376b308484d59d9e8b10cf; one intervening commit had no relevant changes. Planning only; no compiler tests or benchmarks run here.

## Mission and ownership

Remove remaining project-scale fixed costs and repeated semantic work after bc7b29da26's major structural landing. Target cold build throughput, one-body edits in retained and new processes, unchanged CLI invocations and dependency DAG scaling separately. This is an execution decomposition referencing [OPT](../optimization/README.md), [SCO](../semantic-compilation-optimization/README.md), [SBUD](../semantic-analysis-budget-optimization/README.md) and [ARTF003](../../implementation/ARTF003-incremental-compilation/PROGRAM.md). The latter remains canonical implementation lifecycle; docs/spec remains normative. Do not implement a second query engine, CFG, artifact trust model, or scheduler. Existing implementation work is reused and verified, not redone. Runtime-only optimization is out of scope.

## Delivery order

Start SCN-001 immediately, then three independent tracks with coordinated owners: incremental S6/S7 (002/003 co-developed), S8 (004), S9A (005), S9B/value reuse (006); flow 007 → 008, with 009 → 010 integrated and 011/012 resource gates; fixed overhead 013 and 014 → 015, 016 → 017. Then profile-gated 018–022. SCN-023 closes last. Do not wait for the entire baseline campaign before safe structural fixes, but capture per-ticket baseline before each change. Evidence-only green is not body provider avoidance if the value is unavailable. Durable admission reuse requires trusted provenance, not merely a digest.

## Ticket register

| Task | Scope | Priority | Dependencies |
|---|---|---|---|
| [SCN-001](tickets/SCN-001-qualification-baseline.md) | Establish post-landing release baseline and attribution | P0 foundation | — |
| [SCN-002](tickets/SCN-002-pre-provider-query-gates.md) | Finish ARTF003 S6 pre-provider reuse gates | P0 incremental | 001 (instrumentation) |
| [SCN-003](tickets/SCN-003-source-syntax-summaries.md) | Introduce portable declaration/source summaries (ARTF003 S7) | P0 incremental | 002 foundation; may co-develop |
| [SCN-004](tickets/SCN-004-open-world-candidate-buckets.md) | Partition open-world candidate authority (ARTF003 S8) | P0 incremental correctness | 002 |
| [SCN-005](tickets/SCN-005-callable-body-evidence.md) | Certify cross-process CallableBody dependencies (ARTF003 S9A) | P0 incremental | 002, 003, 004 |
| [SCN-006](tickets/SCN-006-body-value-reuse.md) | Enable measured body value reuse and package resumption locality (S9B/S12) | P0 incremental; gated | 005 |
| [SCN-007](tickets/SCN-007-flow-transfer-identity.md) | Complete executable CFG transfer attachment | P0 cold/changed body | 001 |
| [SCN-008](tickets/SCN-008-cfg-dirty-worklist.md) | Implement executable dirty CFG fixed-point solver | P0 cold/changed body | 007, 001 |
| [SCN-009](tickets/SCN-009-definitive-relation-scope.md) | Extend definitive relation memo across top-level calls within exact authority | P1 semantic; enables 010 | 001 |
| [SCN-010](tickets/SCN-010-probe-local-exact-reuse.md) | Reintroduce sound probe-local semantic helper reuse | P0/P1 flow | 007, 009; 008 for transfer integration |
| [SCN-011](tickets/SCN-011-remaining-budget-coverage.md) | Qualify resource ownership, coverage and GADT/row search | P0 correctness / P1 scaling | 001; coordinate 008–010 |
| [SCN-012](tickets/SCN-012-finite-grant-certification.md) | Finish finite iteration grant and static budget boundary | P0 correctness | 001, 011; coordinate 008 |
| [SCN-013](tickets/SCN-013-scheduler-delta-journal.md) | Remove transactional whole QueryScheduler snapshots | P1 retained session | 001 |
| [SCN-014](tickets/SCN-014-freshness-order-and-projection.md) | Reorder cheap freshness and remove duplicate object reads | P0 no-op / low risk | 001 |
| [SCN-015](tickets/SCN-015-authenticated-admission-reuse.md) | Reuse admission across exact trust boundaries | P0 no-op; authority gated | 014 |
| [SCN-016](tickets/SCN-016-shared-dependency-artifact-bytes.md) | Share immutable dependency artifact backing | P1 package / low risk | 001; coordinate 014/015 |
| [SCN-017](tickets/SCN-017-package-dag-locality.md) | Limit package worker dependencies and coordinate worker memory | P1 workspace | 001, 016 (optional shared backing) |
| [SCN-018](tickets/SCN-018-historical-binder-index.md) | Index historical type-parameter semantic identity | P1 generic/incremental | 001 |
| [SCN-019](tickets/SCN-019-row-streaming-diff.md) | Avoid unnecessary row shape temporary allocations | P1/P2 row-heavy | 001, 011 resource contract |
| [SCN-020](tickets/SCN-020-parser-consumption.md) | Eliminate discarded native parser token clones | P2 measure first | 001 |
| [SCN-021](tickets/SCN-021-lexical-symbol-index.md) | Index active lexical locals and upvalue descriptors | P2 measure first | 001 |
| [SCN-022](tickets/SCN-022-remaining-hotspots-and-deferrals.md) | Profile remaining solver, static evaluation, query graph and lowering hotspots | P2 conditional | 001; after 006/008/015 |
| [SCN-023](tickets/SCN-023-final-qualification.md) | Qualify integrated speed, correctness and resource scaling | P0 release gate | 001–021 applicable; 022 only promoted work |

See [ticket index](tickets/README.md), [status](STATUS.md), [decisions](DECISIONS.md), [verification matrix](verification/README.md). All tickets open as execution work; prior completed portions remain completed. Ranks are hypotheses about structural leverage, not measured speedups.

## Expected outcomes by scenario

| Scenario | Main tickets | Structural gate |
|---|---|---|
| New-process body edit | 002–006 | pre-provider green with available values; dependency closure |
| Cold/edited large function | 007–012 | node-local flow convergence, exact helper reuse |
| Retained-session edit | 013, 007–010, 018 | delta-sized transaction and transfer work |
| No-op CLI | 014–015 | no wasted incompatible admission; reuse only authorized receipts |
| Multi-package | 016–017 | zero duplicate dependency byte copies; exact closure workers |
| Generic/record/frontend | 018–022 | measured hotspots only |

## Implementation discipline

Use isolated toolchain/Universe artifacts and build targets. Preserve concurrent changes; never force-push or reset shared state. Record source/producer fingerprints, changes and negative results. Update original ticket status with exact partial/structural/measured distinction; use links rather than duplicate work. Tests must establish history independence and clean/incremental artifact byte parity (or document separately approved nondeterminism), no stale evidence, and exact resource terminals. No budget increases to mask replay. No source edits authorized by creation of this plan.
