# Release archon check — 08:08 candidate package matrix

Date: 2026-12-08 (local time, UTC+03:00).

## Provenance and protocol

- Source HEAD: `89fa9338f45d5be29527602568db8453853e3abb`, branch feat/const-data, dirty working tree. [Source status](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/source-status.txt), [tracked source diff](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/source-code.diff). Snapshot captures checkout at benchmark start, not an independently verified build-time tree.
- Archon SHA-256: `ae80c42ecc5638d06e541a8ac5b25e75796861dbc0617116ee09ceed3d431bb2`. Existing release target timestamp 08:08; a byte-identical executable snapshot was used for all samples. Its digest also matches archon.pre-selected-opt-20261208; do not infer that later selected tasks were built into this release.
- Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`. Same as previous expanded release.
- Host: Darwin 25.5.0 arm64; rustc: rustc 1.99.0-nightly (af3d95584 2026-07-09).
- Release perf-observability target, no perf report requested. Not a separate feature-off build. One cold and three warm fresh-process samples per package; same canonical sandbox semantics and ordering as previous expanded release. Cold clears copied package-root .telos state and target; warm retains them. No developer cache deletion.
- [Harness snapshot](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/harness.py), [before digests](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/digests-before.txt), [after digests](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/digests-after.txt). Invocation and raw stdout/stderr in per-package evidence. All timings in milliseconds.
- Immediate comparison: [previous expanded release](2026-12-08-archon-check-release-expanded.md) ([raw evidence](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check)); original [December 7 baseline](../release-2026-12-07/2026-12-07-archon-check-release-baseline.md) used target-only cleanup and 3/5 samples; historical comparison is descriptive. [ACQ-004](../../../../plans/archon-check-performance-qualification/evidence/acq-004-release-2026-12-07-235913/COMPARISON.md) used 3/5 isolated samples.
- One cold sample has no meaningful dispersion estimate. Warm MAD is calculated on successful runs; failed runs excluded from speedups. Changes are cumulative, not a controlled single-optimization A/B.

## Immediate release comparison

| Package | Prior cold | New cold | Cold reduction | Prior warm | New warm | Warm reduction | Warm speedup | Passes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | 18,551.85 | 9,702.16 | +47.70% | 3,797.33 | 3,572.76 | +5.91% | 1.063× | 4/4 |
| cli | 2,226.10 | 2,175.24 | +2.28% | 2,023.33 | 2,012.26 | +0.55% | 1.006× | 4/4 |
| http | 2,128.54 | 2,008.43 | +5.64% | 1,974.60 | 1,918.65 | +2.83% | 1.029× | 4/4 |
| hypothesis | 5,709.37 | 3,711.55 | +34.99% | 2,758.23 | 2,463.90 | +10.67% | 1.119× | 4/4 |
| measure | 2,306.42 | 2,154.57 | +6.58% | 2,176.33 | 2,112.07 | +2.95% | 1.030× | 4/4 |
| testkit | 1,605.36 | 1,503.31 | +6.36% | 1,568.73 | 1,492.63 | +4.85% | 1.051× | 4/4 |
| nanoid | — | — | — | — | — | — | — | 0/4 |
| uuid | 1,497.05 | 1,304.02 | +12.89% | 1,288.62 | 1,205.84 | +6.42% | 1.069× | 4/4 |
| slotmap | 1,459.23 | 1,226.16 | +15.97% | 1,276.66 | 1,189.72 | +6.81% | 1.073× | 4/4 |
| weave | 5,950.91 | 4,372.93 | +26.52% | 3,402.39 | 3,163.77 | +7.01% | 1.075× | 4/4 |
| weave-composable-api | 3,178.40 | 3,298.54 | -3.78% | 3,109.04 | 3,221.79 | -3.63% | 0.965× | 4/4 |

**Successful checks: 40/44.**

## Cumulative comparison with December 7 baseline

| Package | Original cold | New cold | Cold reduction | Original warm | New warm | Warm reduction | Warm speedup |
|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | 13,932.23 | 9,702.16 | +30.36% | 13,921.66 | 3,572.76 | +74.34% | 3.897× |
| cli | 5,535.24 | 2,175.24 | +60.70% | 5,763.16 | 2,012.26 | +65.08% | 2.864× |
| http | 11,322.14 | 2,008.43 | +82.26% | 11,866.85 | 1,918.65 | +83.83% | 6.185× |
| hypothesis | 13,185.26 | 3,711.55 | +71.85% | 12,334.78 | 2,463.90 | +80.02% | 5.006× |
| measure | 8,184.55 | 2,154.57 | +73.68% | 8,244.85 | 2,112.07 | +74.38% | 3.904× |
| testkit | 5,107.88 | 1,503.31 | +70.57% | 5,023.49 | 1,492.63 | +70.29% | 3.366× |
| uuid | 2,914.58 | 1,304.02 | +55.26% | 3,010.45 | 1,205.84 | +59.94% | 2.497× |
| slotmap | 2,875.71 | 1,226.16 | +57.36% | 2,747.57 | 1,189.72 | +56.70% | 2.309× |
| weave | 17,109.91 | 4,372.93 | +74.44% | 16,578.48 | 3,163.77 | +80.92% | 5.240× |
| weave-composable-api | 25,754.97 | 3,298.54 | +87.19% | 25,662.21 | 3,221.79 | +87.45% | 7.965× |

## Comparison with post-ACQ-004 release

| Package | State | ACQ-004 | New | Reduction | Speedup |
|---|---|---:|---:|---:|---:|
| ecom | cold | 20,392.82 | 9,702.16 | +52.42% | 2.102× |
| ecom | warm | 5,239.62 | 3,572.76 | +31.81% | 1.467× |
| cli | cold | 3,465.62 | 2,175.24 | +37.23% | 1.593× |
| cli | warm | 3,447.28 | 2,012.26 | +41.63% | 1.713× |
| measure | cold | 3,288.25 | 2,154.57 | +34.48% | 1.526× |
| measure | warm | 3,279.51 | 2,112.07 | +35.60% | 1.553× |
| weave-composable-api | cold | 6,153.47 | 3,298.54 | +46.40% | 1.866× |
| weave-composable-api | warm | 5,937.40 | 3,221.79 | +45.74% | 1.843× |

## Raw results and variability

| Package | Cold ms (rc) | Warm ms (rc) | Warm MAD | Warm min–max | Evidence |
|---|---|---|---:|---|---|
| ecom | 9702.16 (0) | 3579.64 (0), 3572.76 (0), 3525.84 (0) | 6.88 | 3,525.84–3,579.64 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/ecom/) |
| cli | 2175.24 (0) | 2075.70 (0), 2012.26 (0), 1950.02 (0) | 62.24 | 1,950.02–2,075.70 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/cli/) |
| http | 2008.43 (0) | 1919.36 (0), 1918.65 (0), 1898.22 (0) | 0.71 | 1,898.22–1,919.36 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/http/) |
| hypothesis | 3711.55 (0) | 2494.38 (0), 2418.67 (0), 2463.90 (0) | 30.49 | 2,418.67–2,494.38 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/hypothesis/) |
| measure | 2154.57 (0) | 2112.07 (0), 2063.33 (0), 2232.24 (0) | 48.74 | 2,063.33–2,232.24 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/measure/) |
| testkit | 1503.31 (0) | 1508.10 (0), 1492.63 (0), 1471.83 (0) | 15.48 | 1,471.83–1,508.10 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/testkit/) |
| nanoid | 1228.75 (65) | 1182.20 (65), 1195.11 (65), 1171.48 (65) | — | —–— | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/nanoid/) |
| uuid | 1304.02 (0) | 1224.41 (0), 1204.18 (0), 1205.84 (0) | 1.67 | 1,204.18–1,224.41 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/uuid/) |
| slotmap | 1226.16 (0) | 1180.14 (0), 1189.72 (0), 1189.87 (0) | 0.15 | 1,180.14–1,189.87 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/slotmap/) |
| weave | 4372.93 (0) | 3162.62 (0), 3163.77 (0), 3361.55 (0) | 1.15 | 3,162.62–3,361.55 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/weave/) |
| weave-composable-api | 3298.54 (0) | 3175.03 (0), 3221.79 (0), 3388.27 (0) | 46.75 | 3,175.03–3,388.27 | [raw](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808/matrix/weave-composable-api/) |

## Interpretation

- Sum of 10 comparable successful package cold medians: 44,613.23 → 31,456.92 ms (+29.49%, 1.418×). This is a synthetic serial total, not measured workload throughput.
- Sum of 10 comparable successful package warm medians: 23,375.26 → 22,353.38 ms (+4.37%, 1.046×). This is a synthetic serial total, not measured workload throughput.
- Ecom cold improvement is consistent with graph-capture revision reuse; phase-level causality is not established by this run. Warm fixed-cost attribution remains open.
- This timing matrix is not full regression or Q3 qualification. Cold sample repetition and observer feature-off release certification remain open. No commit or push performed.


- Nanoid failed all four checks with the same previous diagnostic: `associated.generic.underconstrained` at `packages/nanoid/src/generator.telos:36:20` (`if _default == None`). WCA is 3.78% slower cold and 3.63% slower warm; repeat before declaring a regression.
- Binary and Universe before/after digests matched exactly. Pinned executable relocated after measurement to `/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.benchmark-20261208-0808` to keep binaries out of repository documentation.

## Follow-up provenance correction (08:25)

[Investigation](../../../../plans/archon-check-performance-qualification/analysis/release-0808-provenance-and-followup.md) confirms this is the pre-ACQ-022–024 release, with about 20 seconds of initial debug compilation overlap. Treat original matrix as directional, not controlled certification. Pinned original-Universe WCA repeat (3 cold/5 warm) returned 2996.11/3064.22 ms (8/8 successful); suspected regression not reproduced. Pinned Ecom detailed attribution graph capture 23.61 ms, semantic update 4014.62/1223.84 ms, toolchain load 978.88/943.61 ms; single diagnostic samples only. First unpinned follow-up invalidated by concurrent Universe replacement/restoration. Final selected-slice release and feature-off qualification remain open.
