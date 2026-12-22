> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 07 · Settle expensive body dependencies before revisiting consumers

Scoped ticket [T0193](../../../../../../tasks/closed/opt.compile.archon.provider-avoidance-and-acquisition-stabilization.md). The acceptance audit records the remaining proposal scope and qualification limits.


**Priority P0 for cold body analysis.** Reduce repeat executions inside a single semantic update. Measure the cause of each repeat before changing the order. Preserve all necessary convergence.

## New analysis of existing release traces

For each `callable_body.checker` span I followed parent IDs to its `callable_body.request` and grouped occurrences by complete `callable_key` within each trace, including project identity. The first checker occurrence counts once. Later occurrences include retries and checks of legitimately changed inputs.

| Ecom check | Distinct keys | Checker calls | Later calls | Later checker ms | Total checker ms |
|---|---:|---:|---:|---:|---:|
| [Cold closure](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) | 960 | 1,183 | 223 | 396.8 | 1,168.2 |
| [Warm root](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) | 298 | 362 | 64 | 89.4 | 388.1 |

About 34% of the historical cold checker time occurred after a key's first execution. The 71 later declaration checks contributed 261.8 ms. Start with DynamicPropertySession.nextAttempt, Shrinker.shrink and SearchEngine.search. For the warm root, module functions contributed 77.3 ms across 40 later calls, led by manufacturing.requirements. These totals bound the opportunity in the checker. They do not establish that any two attempts read identical facts.

### Cross-package check

Applying the same grouping to warm debug reports at 89fa9338f45d shows how much the opportunity varies. These samples identify useful tests. Keep them separate from the release timings above.

| Package | Distinct keys | Later calls | Later ms / all checker ms |
|---|---:|---:|---:|
| [cli](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/cli/perf/state-warm-01.json) | 160 | 103 | 1,414 / 2,594 |
| [weave-composable-api](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/weave-composable-api/perf/state-warm-01.json) | 669 | 238 | 1,337 / 3,707 |
| [measure](../../archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/matrix/measure/perf/state-warm-01.json) | 289 | 69 | 95 / 428 |

CliSchema.validateStructure entered the checker four times with 327.6 ms in later calls. renderHelp, completionItems and scanner.scan each entered three times. Record their exact invalidations first. In Weave, use Registry.discover and SurfaceCompat.compare. Keep Measure as the lower-cost control. A loop inside a repeated body can contribute to both this measurement and [11](../../../../../../plans/optimization/compiler/incremental/11-solve-nested-loops-by-dirty-transfer.md). Remeasure after the first optimization.

## Why the order is actionable

In `telos-semantic/src/session.rs` the initial body pass traverses declaration families and then module functions in shard and statement order. `integrate_downstream_callable_body` calls `publish_callable_body_validation`, which can publish an effective signature and refresh dispatch. The convergence loop absorbs product changes, settles witness routes and heads, drains consumers, and retries blocked work. `db/query.rs` also abandons attempts on unavailable static constants. A consumer can do expensive work before a prerequisite settles. ACQ-003 already removed wholesale late module reanalysis. Preserve that staging.

## Plan

1. Give each actual provider invocation a local attempt ordinal. Capture phase, source input, declared and effective contract versions, exact observation changes since the previous attempt, triggering product transition, pending static owner, blocked status and completion. Associate checker and post-checker time with those records. Partition repeats into changed observable reads, changed input, newly current equal evidence, earlier blockage, and unexplained. Use the first stale edge and all additional causes. An unexplained repeat needs diagnosis before optimization.
2. Build scheduling hints from existing observed producer edges and the canonical resolver's already available exact routes. Start with a fixture where expensive consumers precede a shared producer with changing return validation. Use a stable dependency order for acyclic work and retain the existing deterministic loop inside strongly connected components. For a true cold start with no known edges, keep source order until dependencies are discovered. Do not manufacture a call graph from selector spelling. Record separately how much of the measured cold population this can reach.
3. Batch pending consumer wakeups until their already-known dirty producers are settled. Use the existing convergence frontier and tentative-read parking machinery. Deduplicate queued work only while equivalent producer versions are pending. A newly observed transition must wake the consumer again. Service a precise blocked owner through the normal driver. Keep reverse edges for absent and rejected candidates and preserve proof barriers.
4. Retain semantic publication through existing queries. Verify canonical allocation order, diagnostics, proof outcomes and budget charges under the proposed schedule. If reordering alters identity or a resource terminal, constrain the optimization to equivalent work coalescing within the original order. Keep the original scheduler available for differential runs. Avoid speculative early success based on a declared return.

## Gates

Use `session.rs` convergence tests plus semantic integration cases for a reversed chain, fan-in diamond, mutually recursive inferred results, changed witness rejection, competing guarded candidates, blocked static demand, module-value reads and precise SCC exhaustion. Compare normalized products, observations, diagnostics, stable exported identities and deterministic artifact content across repeated executions. Test producer edits and reversions as well as cold runs.

On a known acyclic fixture require one expensive consumer execution after its producers settle. On the historical workloads report later executions by cause, avoided checker and publication time, additional scheduling cost and wall medians in observer-off release. Require a net gain on the affected workload. If repeats mainly reflect required changes or no producer information is available early enough, defer that cohort. Do not suppress transitions to reach a count target.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Do not begin by reordering bodies. First make every repeated provider execution explainable. Scheduling hints may only use semantic dependencies already observed or exact routes already resolved by the canonical compiler.

### Files and symbols

- `telos-semantic/src/session.rs`
  - initial callable-body pass
  - convergence work/frontier
  - `publish_callable_body_validation`
- `telos-semantic/src/db/query.rs`
  - callable-body lifecycle/reuse/provider dispatch
- dependency index APIs in `telos-semantic/src/db`
- semantic integration/convergence tests

### 1. Add an attempt-cause ledger

Record one bounded trace record per actual provider entry:

```rust
struct BodyAttemptTrace {
    callable: CallableId,
    ordinal: u32,
    phase: BodyAttemptPhase,
    input_fingerprint: InputFingerprint,
    declared_contract: Option<ProductFingerprint>,
    effective_contract: Option<ProductFingerprint>,
    trigger: Option<QueryKey>,
    blocked_owner: Option<QueryKey>,
    observation_delta_count: u32,
    outcome: BodyAttemptOutcome,
}
```

Do not retain the full observation graph in production telemetry. Detailed test/diagnostic builds may associate the first changed observation and counts.

Classify every later attempt as one of:

- changed source/input;
- changed observed producer;
- newly current equal evidence;
- prior blocked prerequisite now available;
- retry after required invalidation;
- unexplained.

An unexplained cohort blocks scheduling changes.

### 2. Derive ordering hints from existing dynamic authority

For a body with known reverse/forward dependency evidence, derive producer precedence only from exact `QueryKey` relationships already stored by the semantic DB.

Use canonical resolver results only when they already identify an exact producer. Do not infer a call graph from selector text.

For a true cold body with no evidence, preserve source order until its first execution discovers dependencies.

### 3. Schedule the acyclic portion stably

Build a temporary per-update body scheduling graph from known dirty producer edges.

Use a stable topological order whose tie-breaker is the current source/canonical body order. For strongly connected components, keep the existing deterministic convergence loop and ordering.

Do not use a graph cycle as permission to suppress an execution.

### 4. Coalesce wakeups while known producers remain dirty

Represent a parked consumer with the producer versions it is waiting for:

```rust
struct PendingBodyWake {
    consumer: CallableId,
    pending: BTreeMap<QueryKey, ProductFingerprint>,
}
```

If several already-known dirty producers transition before the consumer runs, enqueue the consumer once after the pending set settles.

If any producer transitions again after the consumer's recorded version, wake it again. Equal product values with a changed observation frontier are not automatically suppressible.

Blocked exact static owners continue through the current demand driver.

### 5. Preserve publication and budget semantics

Body providers still publish through the existing query APIs. Scheduling changes only when work becomes runnable; it does not predeclare success.

Preserve:

- canonical allocation/identity order;
- first terminal diagnostic;
- query/SCC budget charging;
- cancellation points;
- failed-revision recovery.

If stable reordering changes any of those on a fixture, constrain the optimization to coalescing within the original order for that class.

### 6. Tests

Create:

- reversed producer→expensive-consumer chain;
- fan-in diamond;
- mutually recursive inferred-return SCC;
- witness acceptance/rejection transition;
- guarded competing candidates;
- blocked static demand;
- module-value read;
- equal producer value with changed dependency frontier.

For the acyclic known-edge fixture, require one expensive consumer provider execution after all known dirty producers settle.

Compare normalized products, observations, diagnostics, exported stable identities and terminal ordering to the original scheduler.

### 7. Remeasure after ticket 03

Ticket 03 removes native-dispatch setup from many body-related contexts. Recompute later-attempt time after that lands; do not apply the historical 396.8 ms opportunity unchanged.

Report later executions by classified cause and avoided checker/post-publication time. Defer cohorts whose repeats are semantically required.
