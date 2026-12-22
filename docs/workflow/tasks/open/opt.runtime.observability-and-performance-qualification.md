---
ticket_code: T0043
---

# opt.runtime.observability-and-performance-qualification — Establish attributable performance baselines and regression gates

Priority: P0 for instrumentation; final qualification last | State: OPEN | Classification: measurement gap | Workstreams: T00, T60 | Depends on: none for instrumentation; final gate depends on opt.runtime.typing-authority–009.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

Current evidence demonstrates useful structural improvements and successful earlier packages, but is not a controlled release performance baseline.

- Parser (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-typing-followup/opt-followup-parser.log`): 102/102, 125.53 s, 1,192,083,456 bytes maximum RSS; HTTP (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-typing-followup/opt-followup-http.log`): 6/6, 49.90 s, 955,482,112 bytes RSS. Single earlier debug CLI runs combine compile/install/runtime, not isolated guest phase or matched speedup.
- Earlier typing matrix (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-typing-followup/opt-typing-matrix.log`) 84/84; later fresh Universe matrix (unavailable in this checkout, `../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/typing-fresh.log`) 84/84 before further semantic edits. No claim these prove current dirty revision. Latest Ecom exits before execution (opt.semantic.package-correctness-blockers).
- Existing `telos-observability/src/metric.rs` and `telos-core/examples/perf_observability_profile.rs` support query/relation/store counters, specialization requests/hits/misses, adapter and hierarchy counts, binding recipe instantiations and environment insertion. Extend current infrastructure. No validated full package phase attribution, native allocation bytes, live metadata plateau, release scaling or observer overhead measurements.
- Worktree is concurrent; HEAD alone is not the source fingerprint. Distinguish producer, Universe and source hashes. Historical scratch paths are not permanent evidence.

## Implementation scope

- Instrument compile/link/semantic analysis/static eval/artifact export, decode/validation/relocation/install, Universe/module initialization and guest execution independently. Extend existing perf harness or CLI feature wiring after checking manifests. Disable diagnostic tracing for representative normal release runs; compare instrumented overhead.
- Record world scans/records visited, actual query executions and reasons, adapter builds, hierarchy builds, specialization/recipe/proof requests and reuse, type/environment/evidence inserts and live bytes, overlay copies/commit, cache occupancy/evictions, class-map copies, guest instruction work, and native/guest allocation attribution. Counters should reflect actual performed work; absent measurements are not zero.
- Pin branch, HEAD, full dirty-source fingerprint, build features, executable and Universe fingerprints, hardware, input/cases and target cache state. Isolate artifacts and build directories; no canonical Universe mutation. Save stdout/stderr, exit code, wall/user/sys, RSS, allocation and phase output. Note concurrent modifications.
- Use exact assertions in controlled workloads; vary unrelated installed metadata independently of relevant graph size, distinct specializations and workload length. Run cold/warm and retained-session incremental fixtures. Compare identical input/build policies; use at least five successful trials (three expensive cold with disclosure), median and range.
- Use current [acceptance](../../plans/optimization/program/typing/ACCEPTANCE.md) and [protocol](../../plans/optimization/program/typing/verification/protocol.md). Provisional targets: 120 s cold heavy build, 10 s unchanged build, 3 s representative retained-session body edit, 30 s parser/HTTP guest suites, 60 s representative Ecom guest, 2 GiB peak RSS. Do not count host Rust rebuild or initial Universe generation as package timing; measure separately. Revisions to targets require evidence and explicit decision.

## Acceptance

- Reproducible release and instrumented release baseline for package and micro fixtures; isolated phase timings, no conflation of failed/censored runs with completion. Complete current parser/HTTP/Ecom suites and source-denied controls.
- Warm world-size independence (100/1k/10k unrelated declarations, provisional <=1.25x median with noise control), zero repeated global work on warmed paths, memory plateau and bounded novel data tests; validate proof and artifact correctness gates.
- Produce per-improvement logs (STRUCTURAL_VERIFIED or MEASURED_VERIFIED as applicable), raw evidence and final status. This is internal architecture qualification; competitive benchmarks remain deferred.

## Recommended design — performance evidence as a first-class engineering product

### Measurement contract

Use existing telos-observability recorder and profile harness, adding missing instrumentation rather than an independent telemetry format. An isolated Universe build now reports 90.520 s semantic, 15.899 s encoding and 18,098 recomputed queries (see [newer debug phase report](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/ecom-post-family-universe-build.txt)). This is useful for prioritization but not a normal release baseline. Separate toolchain build, Universe preparation, package compile, artifact admission/installation and actual guest execution; account for bootstrap/module initialization where applicable.

| Metric kind | Examples | Interpretation |
|---|---|---|
| Monotonic work counter | query execution, hierarchy scans, proof steps, intern requests | Delta per operation/phase; no extrapolated wall time |
| Gauge | live overlay nodes, current cache entries, retained bytes | Sample before/warm/after GC, include peaks |
| Distribution | candidate count, proof depth, allocations per call | Count/sum/max or histogram; avoid per-call unbounded retention |
| Duration span | semantic, lowering, encode, install, guest | Nest with explicit exclusive/inclusive semantics; don't sum nested spans twice |
| Outcome | complete, refuted, blocked, cancelled, timeout, invalid artifact | Keep failures separate; no zero-duration substitute |

Instrument registry rows visited and actual work eliminated, not only function entry counts. For cache misses count complete, incomplete, invalidated, evicted, budget-limited distinctly when useful. Native allocator and guest heap metrics must be separately named; macOS RSS is process high-water, not live metadata bytes. Measure observer overhead with the same release binary/config where feature permits and normal release separately.

### Proposed run manifest

Each baseline/post-change record under subplan evidence should contain machine-readable configuration plus raw output and human-readable interpretation. Required fields: date, branch/HEAD, dirty source manifest hash (tracked diff plus untracked relevant source, Cargo.lock and build features), executable hash, producer/schema and Universe hash, package/dependency manifest/content fingerprints, CPU/RAM/OS, release/debug profile, flags/limits, cache state, workload identity/size and registered tests, command, exit outcome, timing, counters, retained bytes and profile paths. Do not store secrets or arbitrary unrelated user files in provenance. Revalidate executable/artifact hashes after runs. A HEAD match alone is insufficient on concurrent worktree.

### Experiment matrix and implementation decisions

| Experiment | Independent variable | Hold fixed | Gate |
|---|---|---|---|
| Warm call scaling | Unrelated installed declarations 100/1k/10k | Relevant receiver/recipe, call count | Zero global scans/builds after warm; median ratio provisional <=1.25 with noise control |
| Relevant graph scaling | Type DAG/union/record size | Unrelated world | Work proportional to relevant traversal or explicitly bounded; no hidden expansion |
| Specialization cardinality | Distinct parents/receivers/args | Number of invocations | Miss/entry growth accounted; bounded caches |
| Repeated metadata lifetime | Ten identical batches after warmup | Inputs, authority | No additional canonical entries; live bytes plateau |
| Novel types / failure | New shapes, low injected limits | Resource policy | Reclaim or typed bounded failure; atomicity |
| Incremental compiler | No change/private/public/constraint edit | Retained session, source baseline | Correct dependency closure and reuse |
| Artifact installation | Number of classes/modules/pools | Guest workload | Isolate decoding/indexing/recapture/retention |
| Real packages | Parser, HTTP, Ecom | Toolchain and inputs per paired run | Complete registered execution and phase targets |

Use a deterministic guest output/checksum/assertions to prevent optimizing away work. Confirm actual fixture reaches target path (the inherited reflection test previously failed before counters). Source-denied fixture removes provider sources after artifact generation and before consumer compile; remove consumer sources before executable run, keeping manifests/needed markers. Separate fixture setup failures from code failures.

Start with a small instrumented profile to prioritize tickets, then normal release baseline. Reuse existing perf harness workload names and verify actual feature wiring; do not assume archon has a --perf flag. Record 5 successful independent timing trials (3 if expensive cold with disclosure) and median/range, warmup/cache conditions, system load and thermal variation. Don't run competing Cargo builds/profilers during timed trials. Timeouts are right-censored observations, not completion. Run controlled before/after on same workload and compatible authority, record unavoidable source changes. Do not claim cumulative percentage improvements from incomparable runs.

### Closure protocol

First gate correctness (all intended tests and exact artifact outputs), then structural counters (no redundant global work), then quantitative release and retention targets. Report each gate independently so a semantic blocker cannot be hidden by fast failure. Keep provisional numeric thresholds from ACCEPTANCE.md until evidence-based approval to adjust; they are not language specifications. Record a verified-improvement log only for independently established work removal, distinguishing structural counts from measured wall-time/bytes. Final qualification links all ticket evidence and states remaining transitional limitations. Competitive benchmarking is a separate later subplan.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED measurement gap; instrumentation is materially present.**

The current tree already exposes query lifecycle/invalidation counters, runtime adapter/hierarchy counters, recipe/specialization counters and several heap/overlay work counters. This audit also obtained multiple focused debug correctness results, but none is a controlled release performance baseline.

The ticket remains necessary because current package observations mix toolchain compilation, Universe construction, package compilation, artifact installation and/or guest execution; failed qualification runs are censored; the dirty worktree changes concurrently; and retained metadata/guest heap bytes are not yet reported as a complete phase-owned resource ledger.

Do not respond by adding a second telemetry system. Extend the existing recorder with the missing counters identified by the verified tickets and produce source-identifiable release/instrumented-release manifests. Debug fixture durations in this audit are correctness evidence only.

See `../audits/2026-12-03-architecture-verification/performance-attribution.md`.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.compile.qualification-baseline](opt.compile.qualification-baseline.md), [opt.compile.final-qualification](opt.compile.final-qualification.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Follow-up implementation detail (2026-12-05)

Green verdict vs actual provider-free settlement vs value service must be separate; no-op stats cannot be default unmeasured. See [opt.compile.qualification-baseline](opt.compile.qualification-baseline.md), [opt.compile.final-qualification](opt.compile.final-qualification.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Runtime counters and scoped compile attribution are present. Final qualification still requires matched compilation, resource and package measurements with explicit timer boundaries.

Source anchors: `telos-core/src/vm/runtime_counters.rs::dump_summary`; `telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
- [optimization/ide/inference/verification.md](../../plans/optimization/ide/inference/verification.md)
- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
