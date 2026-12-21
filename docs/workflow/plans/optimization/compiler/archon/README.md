# Archon check performance qualification and optimization targets

State: **ACQ-039 qualified; branch integration stabilization remains open on the `packages/telos` Archon check and promoted-package tests**<br>
Branch: `feat/const-data`  
Date: 2026-12-08<br>
Primary task: [opt.compile.qualification-baseline](../../../../tasks/open/opt.compile.qualification-baseline.md)

## Mission

Produce a trustworthy, reproducible performance qualification of `archon check`, identify the work that dominates cold, exact no-op, and edited checks, and ratify the next optimization targets from measured evidence rather than structural expectation alone.

The final deliverable is [REPORT.md](REPORT.md): one integrated report containing the corrected benchmark protocol, raw and summarized release measurements, phase/provider attribution, defects found in the measurement and CLI paths, source-level explanations, and a decisive ordered optimization program.

## Rules

1. Measurement correctness precedes optimization. A state-cold result must isolate package-local `.telos` generations as well as `--target-dir`; every process/cache dimension must be named explicitly.
2. Release wall time and instrumented attribution are separate datasets. Instrumentation overhead must not be silently mixed into release numbers.
3. Existing observability is reused. New counters or phase spans extend `telos-observability`; no parallel metrics system is introduced.
4. Structural scaling evidence is not a package speedup claim. Every optimization direction must cite either measured package evidence or be labelled a hypothesis requiring measurement.
5. Existing task ownership is preserved. Tasks are moved to `docs/workflow/tasks/open` only when this plan actually starts their implementation or qualification slice.
6. Unrelated worktree edits are protected. Benchmark tooling copies selected package closures into standalone temporary sandboxes so state cleanup cannot destroy developer state or activate repository-workspace semantics.
7. Each implementation turn is bounded: one measurement/tooling defect, one attribution slice, or one optimization activation at a time, with evidence recorded before the next slice.

## Deliverables

- [MEASUREMENT-PROTOCOL.md](MEASUREMENT-PROTOCOL.md) — canonical cold/warm/edit protocol and provenance requirements.
- [STATUS.md](STATUS.md) — bounded execution ledger and active gates.
- [REPORT.md](REPORT.md) — singular final analysis and ratified optimization targets.
- [analysis/semantic-critical-path-optimization-requirements.md](analysis/semantic-critical-path-optimization-requirements.md) — source/history-backed semantic critical-path diagnosis and implementation requirements.
- [tickets/README.md](tickets/README.md) — plan-local ACQ implementation register, with dedicated result logs, existing global owners and outstanding acceptance gates.
- [evidence/](../../../../logs/planning/optimization/compiler/archon/evidence/) — raw logs, JSON, and generated benchmark summaries.
- [scripts/archon_check_benchmark.py](../../../../../../scripts/archon_check_benchmark.py) — isolated-state release benchmark harness with optional per-sample perf reports.
- [scripts/summarize_archon_perf.py](../../../../../../scripts/summarize_archon_perf.py) — per-run phase/query/counter/distribution summary.
- [scripts/compare_archon_perf.py](../../../../../../scripts/compare_archon_perf.py) — cross-package cold/warm attribution comparison.

## Initial hypotheses to test

The first source audit indicates three separable latency classes:

1. **Root check recomputation:** ordinary `BuildAction::Check` calls `check_package` rather than the package incremental build path, and package capture starts with `PackageSemanticSessionSeed::Cold`.
2. **Fresh-process fixed floor:** each invocation reloads and reconstructs the committed Universe artifact and repeats project/toolchain orchestration.
3. **Post-semantic check-only work:** package capture freezes query products, dependency fingerprints, documentation and incremental state even though `check_package_from_resolved_graph` discards the returned compiler image.

All three hypotheses are now measured at package level. Final ranking remains blocked only on semantic-update internal attribution and the edited-source matrix.

## Execution order

### Q0 — Measurement correction

Correct cold/warm terminology and isolate all package-local compiler state. Record exact binary, source, Universe, host, toolchain and dirty-worktree provenance. This slice is owned by `opt.compile.qualification-baseline`.

### Q1 — Release wall-time matrix

Measure dependency-light packages first (`cli`, `measure`, `weave-composable-api`) to isolate root work, then add dependency-heavy and canonical-Universe workloads. Capture state-cold/fresh-process and state-warm/fresh-process medians and dispersion.

### Q2 — Phase attribution

Expose existing `LoadedUniverseArtifact::timings` and existing semantic/query observability at the real `archon check` boundary. Attribute graph realization, dependency admission, source discovery/parse/link, semantic providers, finalization, query freeze, documentation and incremental graph capture.

### Q3 — Exact no-op and edit matrix

Measure exact no-op, body edit, signature edit, import edit, conformance edit, dependency body/interface edit and edit-revert. Provider execution—not merely green evidence—is the primary incremental-work criterion.

### Q4 — Ratify optimization targets

Rank work elimination, fixed-floor reduction, semantic locality and cold algorithmic improvements by measured wall-time leverage, avoidable fraction, frequency and implementation risk. Only then activate planned optimization tickets.
