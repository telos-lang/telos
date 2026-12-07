# Semantic compilation — next-wave execution plan

**Branch:** feat/const-data. **Audit baseline:** ac98856b7b1c165fda97ef09ab5ff5b4956957be, 2026-12-05. Previous detailed source audit bdbd41e6971d69eb4d376b308484d59d9e8b10cf; one intervening commit had no relevant changes. That audit was planning-only; post-weave implementation evidence and current ticket states are recorded in [STATUS](STATUS.md) and linked rank evidence.

**Revalidation:** `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; intervening changes from initial plan are runtime interception/proxy files only, not the audited optimization paths. The follow-up expands all original tasks, adds opt.semantic.retained-session-delta-floor–026 and corrects scope/activation rules. [Review record](verification/plan-review-2026-12-05.md).

## Mission and ownership

Remove remaining project-scale fixed costs and repeated semantic work after bc7b29da26's major structural landing. Target cold build throughput, one-body edits in retained and new processes, unchanged CLI invocations and dependency DAG scaling separately. This is an execution decomposition referencing [OPT](../optimization/README.md), [SCO](../semantic-compilation-optimization/README.md), [SBUD](../semantic-analysis-budget-optimization/README.md) and [ARTF003](../../implementation/ARTF003-incremental-compilation/PROGRAM.md). The latter remains canonical implementation lifecycle; docs/spec remains normative. Do not implement a second query engine, CFG, artifact trust model, or scheduler. Existing implementation work is reused and verified, not redone. Runtime-only optimization is out of scope.

## Delivery order

Start opt.compile.qualification-baseline immediately, then three independent tracks with coordinated owners: incremental S6/S7 (002/003 co-developed), S8 (004), S9A (005), S9B/value reuse (006); flow 007 → 008, with 009 → 010 integrated and 011/012 resource gates; fixed overhead 013 and 014 → 015, 016 → 017. Profile-gated 018–022 and 024 follow the relevant baseline; 025 owns S10 and 026 owns S13. opt.compile.final-qualification closes last, after applicable tasks or explicit evidence-based deferral. Do not wait for the entire baseline campaign before safe structural fixes, but capture per-ticket baseline before each change. Evidence-only green is not body provider avoidance if the value is unavailable. Durable admission reuse requires trusted provenance, not merely a digest.

## Ticket register

| Task | Scope | Priority | Dependencies |
|---|---|---|---|
| [opt.compile.qualification-baseline](../../workflow/tasks/open/opt.compile.qualification-baseline.md) | Establish post-landing release baseline and attribution | P0 foundation | — |
| [opt.compile.pre-provider-query-gates](../../workflow/tasks/open/opt.compile.pre-provider-query-gates.md) | Finish ARTF003 S6 pre-provider reuse gates | P0 incremental | 001A; 002B consumes 003 |
| [opt.compile.source-syntax-summaries](../../workflow/tasks/open/opt.compile.source-syntax-summaries.md) | Introduce portable declaration/source summaries (ARTF003 S7) | P0 incremental | 002A; feeds 002B |
| [opt.semantic.open-world-candidate-buckets](../../workflow/tasks/open/opt.semantic.open-world-candidate-buckets.md) | Partition open-world candidate authority (ARTF003 S8) | P0 incremental correctness | 002 |
| [opt.semantic.callable-body-evidence](../../workflow/tasks/open/opt.semantic.callable-body-evidence.md) | Certify cross-process CallableBody dependencies (ARTF003 S9A) | P0 incremental | 002, 003, 004 |
| [opt.semantic.body-value-reuse](../../workflow/tasks/open/opt.semantic.body-value-reuse.md) | Enable measured body value reuse and package resumption locality (S9B/S12) | P0 incremental; gated | 005 |
| [opt.semantic.flow-transfer-identity](../../workflow/tasks/closed/opt.semantic.flow-transfer-identity.md) | Complete executable CFG transfer attachment | P0 cold/changed body | 001 |
| [opt.semantic.cfg-dirty-worklist](../../workflow/tasks/closed/opt.semantic.cfg-dirty-worklist.md) | Implement executable dirty CFG fixed-point solver | P0 cold/changed body | 007, 001 |
| [opt.semantic.definitive-relation-scope](../../workflow/tasks/closed/opt.semantic.definitive-relation-scope.md) | Extend definitive relation memo across top-level calls within exact authority | P1 semantic; enables 010 | 001 |
| [opt.semantic.probe-local-exact-reuse](../../workflow/tasks/closed/opt.semantic.probe-local-exact-reuse.md) | Reintroduce sound probe-local semantic helper reuse | P0/P1 flow | 007, 009; 008 for transfer integration |
| [opt.semantic.remaining-budget-coverage](../../workflow/tasks/open/opt.semantic.remaining-budget-coverage.md) | Qualify resource ownership, coverage and GADT/row search | P0 correctness / P1 scaling | 001; coordinate 008–010 |
| [opt.semantic.finite-grant-certification](../../workflow/tasks/open/opt.semantic.finite-grant-certification.md) | Finish finite iteration grant and static budget boundary | P0 correctness | 001, 011; coordinate 008 |
| [opt.compile.scheduler-delta-journal](../../workflow/tasks/open/opt.compile.scheduler-delta-journal.md) | Remove transactional whole QueryScheduler snapshots | P1 retained session, conditional | 001A + production caller census |
| [opt.compile.freshness-order-and-projection](../../workflow/tasks/closed/opt.compile.freshness-order-and-projection.md) | Reorder cheap freshness and remove duplicate object reads | P0 no-op / low risk | 001 |
| [opt.artifact.authenticated-admission-reuse](../../workflow/tasks/closed/opt.artifact.authenticated-admission-reuse.md) | Reuse admission across exact trust boundaries | P0 no-op; authority gated | 014 |
| [opt.artifact.shared-dependency-artifact-bytes](../../workflow/tasks/closed/opt.artifact.shared-dependency-artifact-bytes.md) | Share immutable dependency artifact backing | P1 package / low risk | 001; coordinate 014/015 |
| [opt.compile.package-dag-locality](../../workflow/tasks/open/opt.compile.package-dag-locality.md) | Limit package worker dependencies and coordinate worker memory | P1 workspace | 001, 016 (optional shared backing) |
| [opt.semantic.historical-binder-index](../../workflow/tasks/closed/opt.semantic.historical-binder-index.md) | Index historical type-parameter semantic identity | P1 generic/incremental | 001 |
| [opt.semantic.row-streaming-diff](../../workflow/tasks/open/opt.semantic.row-streaming-diff.md) | Avoid unnecessary row shape temporary allocations | P1/P2 row-heavy | 001, 011 resource contract |
| [opt.frontend.parser-consumption](../../workflow/tasks/closed/opt.frontend.parser-consumption.md) | Eliminate discarded native parser token clones | P2 measure first | 001 |
| [opt.semantic.lexical-symbol-index](../../workflow/tasks/open/opt.semantic.lexical-symbol-index.md) | Index active lexical locals and upvalue descriptors | P2 measure first | 001 |
| [opt.compile.remaining-hotspots-and-deferrals](../../workflow/tasks/open/opt.compile.remaining-hotspots-and-deferrals.md) | Profile remaining solver, static evaluation, query graph and lowering hotspots | P2 conditional | 001; after 006/008/015 |
| [opt.compile.final-qualification](../../workflow/tasks/open/opt.compile.final-qualification.md) | Qualify integrated speed, correctness and resource scaling | P0 release gate | applicable 001–022, 024–026; explicit deferrals |
| [opt.semantic.retained-session-delta-floor](../../workflow/tasks/open/opt.semantic.retained-session-delta-floor.md) | Audit and eliminate retained-session global copy/scan floors | P1 measured retained-session | 001; coordinate 002/003 and 013 |
| [opt.semantic.live-universe-revisions](../../workflow/tasks/open/opt.semantic.live-universe-revisions.md) | Implement revisioned live Universe source authority (ARTF003 S10) | P0 correctness / P1 retained Universe | 001; 003 summary contract; coordinate 005/006 |
| [opt.artifact.executable-cache-decision](../../workflow/tasks/open/opt.artifact.executable-cache-decision.md) | Qualify incremental lowering and reconsider executable persistence (ARTF003 S13) | P2 decision gate; P0 parity | 006; 001; coordinate 015/016 |

See [ticket index](tickets/README.md), [status](STATUS.md), [decisions](DECISIONS.md), [verification matrix](verification/README.md). Remaining tickets stay open as execution work; focused closures and their verification strength are recorded in [STATUS](STATUS.md). The post-weave Ecom speedups are linked evidence, while structural-only rank results are not timing claims.

## Expected outcomes by scenario

| Scenario | Main tickets | Structural gate |
|---|---|---|
| New-process body edit | 002–006 | pre-provider green with available values; dependency closure |
| Cold/edited large function | 007–012 | node-local flow convergence, exact helper reuse |
| Retained-session edit | 024, 013 (if active), 007–010, 018 | delta-sized transaction and transfer work |
| No-op CLI | 014–015 | no wasted incompatible admission; reuse only authorized receipts |
| Multi-package | 016–017 | zero duplicate dependency byte copies; exact closure workers |
| Generic/record/frontend | 018–022 | measured hotspots only |
| Retained live Universe | 025 | isolated immutable source revisions |
| Executable reuse | 026 | measured S13 decision after semantic locality |

## Implementation discipline

Use isolated toolchain/Universe artifacts and build targets. Preserve concurrent changes; never force-push or reset shared state. Record source/producer fingerprints, changes and negative results. Update original ticket status with exact partial/structural/measured distinction; use links rather than duplicate work. Tests must establish history independence and clean/incremental artifact byte parity (or document separately approved nondeterminism), no stale evidence, and exact resource terminals. No budget increases to mask replay. No source edits authorized by creation of this plan.

## Delivery and activation clarification

See [dependency and patch order](architecture/delivery-order.md) for explicit hard prerequisites, co-development seams and conditional decision gates. opt.compile.scheduler-delta-journal is activation-gated by a caller census; no production scheduler_mut call was found in inspected session.rs, so it is not presumed a dominant hot path. opt.semantic.retained-session-delta-floor investigates real retained-session floors. opt.compile.freshness-order-and-projection forced cold already skips prior byte loading, but currently still loads graph; preserve lowering/container reuse. opt.artifact.authenticated-admission-reuse durable receipt is optional research, never a required unsafe fast path. opt.compile.final-qualification is a terminal qualification task; numerical IDs need not reflect execution order.
