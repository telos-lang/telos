# Eliminate per-body deep callable signature snapshots

Date: 2026-12-07 (retrospective standalone record, recorded 2026-12-08)
Status: MEASURED_VERIFIED — historical repeated release comparison; broader qualification open
Subplan/task: [ACQ-004](../../plans/archon-check-performance-qualification/tickets/ACQ-004-borrow-current-callable-signatures.md) · [opt.compile.incremental-query-locality](../../tasks/open/opt.compile.incremental-query-locality.md)
Source: Baseline release 72e22ce169a5d7aa43a2ab25141b6c4ec0a97746 / c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d; candidate 89fa9338f45d5be29527602568db8453853e3abb / 0fe1bb35480509360fc90a0d094719e93607bef2e7db34ae41e94577dc8f4f9a; retained source-code.diff and status.. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [callable-body-initial-critical-path.md](../../plans/archon-check-performance-qualification/analysis/callable-body-initial-critical-path.md)

## Problem and baseline

Four body-demand sites cloned and destroyed complete owned signature tables to work around overlapping read/mutation lifetimes. Initial release clone construction alone was WCA 2004.55 ms, Ecom root 1312.00 ms, CLI 414.72 ms, Measure 90.15 ms; drop exposure was debug-only.

## Implemented change

In telos-semantic/src/session.rs, make DownstreamCallableBodyState borrow current signatures and dispatch; revalidate_downstream_callable_body and revalidate_conformance_witness_body return optional ready analyses, then integrate_downstream_callable_body publishes after the immutable borrow ends. Remove snapshot constructor/drop wrappers from module first pass, initial downstream, settled reanalysis and module-value pass. Preserve tentative reads, terminal outcomes, effective signature updates and recomputed disposition on revisits; never hold a stale pass-wide snapshot.

## Verification and results

Debug build passed, 2 lifecycle tests and 18 selected semantic integration tests passed. Release build and four-package repeated matrix completed. Historical detailed reports contain nanosecond interval defects; corrected recorder later passes strict checks (see ACQ-006/qualification note).

| Package | State | Prior median ms | Candidate median ms | Candidate MAD ms | Reduction |
|---|---|---:|---:|---:|---:|
| cli | cold | 4201.39 | 3465.62 | 33.41 | 17.51% |
| cli | warm | 4103.60 | 3447.28 | 18.06 | 15.99% |
| measure | cold | 3661.96 | 3288.25 | 1.52 | 10.20% |
| measure | warm | 3671.56 | 3279.51 | 26.61 | 10.68% |
| ecom | cold | 23254.78 | 20392.82 | 183.20 | 12.31% |
| ecom | warm | 7078.82 | 5239.62 | 135.22 | 25.98% |
| weave-composable-api | cold | 8645.55 | 6153.47 | 75.81 | 28.83% |
| weave-composable-api | warm | 8612.66 | 5937.40 | 17.69 | 31.06% |

Three state-cold and five state-warm observer-off release samples per package; 32/32 successful. Same Universe, fresh process per sample, isolated package closure, Darwin 25.5.0 arm64, rustc 1.99.0-nightly (af3d95584 2026-07-09). Detailed attribution is separate (8 commands); snapshot outcomes/sites empty. Recorded before/after build fingerprints and dirty source diffs mean the medians are historical candidate comparisons, not isolated clean-commit causal estimates.

Raw evidence: [2026-12-07-acq-004-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-07-acq-004-debug/) · [acq-004-release-2026-12-07-235913](../../plans/archon-check-performance-qualification/evidence/acq-004-release-2026-12-07-235913/) · [2026-12-07-acq-001-003-release-walltime](../../plans/archon-check-performance-qualification/evidence/2026-12-07-acq-001-003-release-walltime/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Complete Q3 full edited-source/terminal parity, feature-off and broader package tests as applicable. The deferred ACQ-005 formal dependency replay consolidation is not implemented; do not label it complete.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.
