---
ticket_code: T0090
---

# opt.compile.qualification-baseline — Establish post-landing release baseline and attribution

Priority: **P0 foundation**  
State: **OPEN**
Dependencies: —  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

Current execution plan: [archon-check-performance-qualification](../../plans/optimization/compiler/archon/README.md). Its corrected protocol separates fresh-process state from package compiler state and supersedes the earlier target-dir-only cold/warm terminology for final qualification.

2026-12-07 Q2 progress: real-CLI perf reports are now wired through observability-enabled Archon builds; two retained instrumentation generations produced successful cold/warm reports for `cli`, `measure`, `weave-composable-api`, `weave`, and `ecom`. The current drill-down evidence is [OVERVIEW.md](../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-phase-attribution-drilldown-release/OVERVIEW.md). Package-level ownership is established, including a large incremental-graph portable-identity cost; semantic-update internal attribution and the edited-source matrix remain open. No optimization task has been activated.

2026-12-06 reconciliation: the [rank 0 evidence](../../logs/planning/optimization/program/evidence/post-weave/rank-00-opt.compile.qualification-baseline-opt.runtime.ecom-attribution.md) captures matched Ecom runtime timings and runtime counters. It does not yet establish the required clean/no-op/edited/retained compilation matrix, repeated phase attribution, or provider-free value reuse. Keep opt.compile.qualification-baseline open; do not treat opt.runtime.ecom-attribution runtime evidence as the semantic compilation baseline.

## Existing ownership / references

- [opt.runtime.observability-and-performance-qualification](opt.runtime.observability-and-performance-qualification.md)
- [opt.runtime.allocation-and-memory-observability](../closed/opt.runtime.allocation-and-memory-observability.md)
- [opt.semantic.work-attribution-and-budget-diagnostics](../closed/opt.semantic.work-attribution-and-budget-diagnostics.md)
- [opt.semantic.scaling-regression-and-qualification](opt.semantic.scaling-regression-and-qualification.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

The December 5 structural landing is not a matched release benchmark. Historical debug Universe timing (90.520 s semantic, 15.899 s encoding, 18,098 recomputed queries) is not current evidence. A query marked reused after running its provider is not saved work. Current BuildStats may count all loaded executable modules as rebuilt, and incremental engine encode/validate timings include writing/hash rather than full encoding/admission.

## Source anchors

`telos-observability/src/metric.rs`; `telos-core/examples/perf_observability_profile.rs`; `telos-core/src/incremental/engine.rs::build_inner`; `telos-core/src/toolchain/execute.rs::build_package_artifact_incremental`; `telos-semantic/src/db/mod.rs`; `docs/implementation/ARTF003-incremental-compilation/STATUS.md`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

1. Extend the existing observability recorder, not a separate metrics system. Separate actual provider executions, direct reuse, revalidated reuse, graph green-before-provider, recomputation, and product transitions. Attribute by QueryKind, owner and reason; bound cardinality and observer overhead.
2. Trace stage boundaries from graph realization, source scan/parse/link, admission/decode, semantic providers, flow probes, runtime projection/lowering, encoding, hash/write/publish. Report actual module lowering and reuse rather than loaded-module count. Record bytes read/copied/decoded, phase times, peak and retained RSS, allocation samples and cache entries.
3. Add counters for relation top-level duplicates, transfer replay, scheduler snapshot entries, historical binder scans, row unmatched allocations, candidate bucket sizes, parser clones and lexical slots inspected; use bounded sampled attribution when full recording is expensive.
4. Capture a pinned release and instrumented release baseline before changing each hotspot. Isolate Universe, build/state directories and artifacts; compare clean, no-op, edited and retained sessions, repeat at least five times, report median and dispersion and all failures. Exclude Rust build and separately report Universe preparation. Save raw logs and input/producer/Universe digests.
5. Integrate acceptance with opt.runtime.observability-and-performance-qualification and opt.semantic.scaling-regression-and-qualification rather than duplicate thresholds.

## Invariants and acceptance

Fixture matrix in ../verification/README.md. Verify counters against synthetic known work; observer-off/on comparison; identical semantic outputs. A no-op must not be mislabeled a provider recompute. Baseline commit and environment recorded; no estimated speedup accepted as a measured result.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Patch-level instrumentation contract

**Existing infrastructure:** `QueryMetrics::provider_executions`, `IncrementalRevision::providers_executed`, `BuildStats`, `PerfContext` and `PerfCounter`. The first two counters have different boundaries (DB providers vs dependency oracle execution); do not sum them unless disjointness is demonstrated. See [green.rs](../../../../telos-semantic/src/incremental/green.rs) and [execute.rs](../../../../telos-core/src/toolchain/execute.rs).

| Counter | Increment at | Exclusion |
|---|---|---|
| provider_invocations | Actual provider entry | Reused result, mere request |
| green_without_provider | First settlement of prior node, no provider executed for that node in revision | Recomputed equal result, repeated query requests |
| value_served_without_provider | Successful read of a valid cached/current value before any execution | Evidence-only green, cache digest without admitted value |
| evidence_only_green | Prior dependency fingerprint validated, value not served | Actual value hits |
| early_cutoff | Executed provider returns unchanged product | No execution |
| actual_lowered_modules | Entry to lowering for distinct runtime module | Loaded/admitted modules |
| admission_count / bytes | Actual admission boundary; tag prefix/target/output | Container header-only parse |
| state_copy_entries / bytes | Real copied container entries or backing bytes | Arc handle clone |

Use revision-local settlement accounting, not a count of calls to try_mark_green. Separate exclusive phase time from nested inclusive time; sums of concurrent worker wall times are not end-to-end wall time. Add explicit counters to Unchanged reports rather than returning uninformative default stats. Test a red dependency that recomputes equal, then queries twice: one execution, one cutoff, zero provider-free settlement for that dependency. Test missing value after green. Check output serialization stability and budget/cancellation outcomes with recorder enabled and disabled.

### Deliverables
1. Counter dictionary and instrumentation PR; small exact-count fixture.
2. Matched benchmark manifest + raw measurements using the [protocol](../../plans/optimization/compiler/coordination/verification/benchmark-protocol.md).
3. Ranked phase attribution and per-task baseline references; do not block structurally justified fixes on all workloads finishing.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Capture-local source revision attribution and runtime counters exist. Compilation qualification still needs matched workload manifests, phase boundaries and resource evidence. Use the counter definitions already published in this ticket.

Source anchors: `telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt`; `telos-core/src/vm/runtime_counters.rs::RuntimeIntrinsicCounters`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
