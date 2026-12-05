# SCN-001 — Establish post-landing release baseline and attribution

Priority: **P0 foundation**  
State: **PLANNED / not implemented by this program**  
Dependencies: —  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-010-observability-and-performance-qualification](../../optimization/tickets/OPT-010-observability-and-performance-qualification.md)
- [SCO-014-allocation-and-memory-observability](../../semantic-compilation-optimization/tickets/SCO-014-allocation-and-memory-observability.md)
- [SBUD-003-semantic-work-attribution-and-budget-diagnostics](../../semantic-analysis-budget-optimization/tickets/SBUD-003-semantic-work-attribution-and-budget-diagnostics.md)
- [SBUD-010-scaling-regression-and-qualification](../../semantic-analysis-budget-optimization/tickets/SBUD-010-scaling-regression-and-qualification.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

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
5. Integrate acceptance with OPT-010 and SBUD-010 rather than duplicate thresholds.

## Invariants and acceptance

Fixture matrix in ../verification/README.md. Verify counters against synthetic known work; observer-off/on comparison; identical semantic outputs. A no-op must not be mislabeled a provider recompute. Baseline commit and environment recorded; no estimated speedup accepted as a measured result.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
