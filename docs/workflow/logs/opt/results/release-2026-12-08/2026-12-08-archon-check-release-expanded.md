# Release `archon check` — expanded package benchmark

Date: 2026-12-08

**Status:** 11/11 packages recorded; 10 passed all four samples, nanoid failed all four (exit 65). Complete matrix.

## Provenance and protocol

- Binary: `/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.expanded-check-2026-12-08`
- SHA-256: `ad0f471f039532715f0dca34368423f9256013749e2795ca4f4c12257961cbfa`
- Source HEAD: `89fa9338f45d5be29527602568db8453853e3abb` plus uncommitted working-tree source. [Source diff](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/source-code.diff), [source status](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/source-status.txt), [build log](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/build.log).
- Universe artifact SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
- Host: `Darwin 25.5.0 arm64`; compiler: `rustc 1.99.0-nightly (af3d95584 2026-07-09)`.
- Build: `cargo build --release -p archon --features perf-observability -j 2`, using the preserved release target. No profiling requested in timed runs (observer off).
- Each sample is a new process. Each package has a temporary isolated package/path-dependency closure. One state-cold sample clears sandbox-local .telos and target; three state-warm samples reuse those products. All runs sequential; no CPU-cache flushing.
- Duplicate measure entry in request is deduplicated. No developer package state is deleted.
- Invocation: `archon check --toolchain <worktree> --manifest-path <sandbox-manifest> --target-dir <isolated-target> --offline --plain`.
- Earlier [full release baseline](../release-2026-12-07/2026-12-07-archon-check-release-baseline.md) used three cold and five warm samples, clearing target only. The historical comparison is descriptive (different compiler and source revisions, cold-state definition, sample counts, no baseline Universe hash); not a controlled A/B. The historical binary digest was recorded as `4231d58e7702a2b3ded9875cbf65acceaa18287d2e8523b74d41fdae8a3233c1`.
- Four common packages also compared with the [post-ACQ-004 release certification](../../../../plans/archon-check-performance-qualification/evidence/acq-004-release-2026-12-07-235913/COMPARISON.md) (3 cold / 5 warm, same isolated-state harness). Same Universe digest: True. Source revisions include local changes. Compare medians only for successful runs; failure timings are not successful-check speedups.

## Comparison with previous full release baseline

Milliseconds; positive reduction = faster. All new warm medians use three samples. Cold is a single measurement, not a dispersion estimate.

| Package | Previous rc | Current cold / warm rc | Old cold | New cold | Cold reduction | Old warm | New warm | Warm reduction | Warm speedup |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | 0 | 0 / 0,0,0 | 13,932.23 | 18,551.85 | -33.16% | 13,921.66 | 3,797.33 | +72.72% | 3.666× |
| cli | 0 | 0 / 0,0,0 | 5,535.24 | 2,226.10 | +59.78% | 5,763.16 | 2,023.33 | +64.89% | 2.848× |
| http | 0 | 0 / 0,0,0 | 11,322.14 | 2,128.54 | +81.20% | 11,866.85 | 1,974.60 | +83.36% | 6.010× |
| hypothesis | 0 | 0 / 0,0,0 | 13,185.26 | 5,709.37 | +56.70% | 12,334.78 | 2,758.23 | +77.64% | 4.472× |
| measure | 0 | 0 / 0,0,0 | 8,184.55 | 2,306.42 | +71.82% | 8,244.85 | 2,176.33 | +73.60% | 3.788× |
| testkit | 0 | 0 / 0,0,0 | 5,107.88 | 1,605.36 | +68.57% | 5,023.49 | 1,568.73 | +68.77% | 3.202× |
| nanoid | 65 | 65 / 65,65,65 | 2,811.92 | 1,340.97 | — | 2,929.71 | 1,264.92 | — | — |
| uuid | 0 | 0 / 0,0,0 | 2,914.58 | 1,497.05 | +48.64% | 3,010.45 | 1,288.62 | +57.20% | 2.336× |
| slotmap | 0 | 0 / 0,0,0 | 2,875.71 | 1,459.23 | +49.26% | 2,747.57 | 1,276.66 | +53.54% | 2.152× |
| weave | 0 | 0 / 0,0,0 | 17,109.91 | 5,950.91 | +65.22% | 16,578.48 | 3,402.39 | +79.48% | 4.873× |
| weave-composable-api | 0 | 0 / 0,0,0 | 25,754.97 | 3,178.40 | +87.66% | 25,662.21 | 3,109.04 | +87.88% | 8.254× |

## Comparison with latest post-ACQ-004 release certification

| Package | State | Prior successful median | Current successful median | Reduction | Speedup |
|---|---|---:|---:|---:|---:|
| ecom | cold | 20,392.82 | 18,551.85 | +9.03% | 1.099× |
| ecom | warm | 5,239.62 | 3,797.33 | +27.53% | 1.380× |
| cli | cold | 3,465.62 | 2,226.10 | +35.77% | 1.557× |
| cli | warm | 3,447.28 | 2,023.33 | +41.31% | 1.704× |
| measure | cold | 3,288.25 | 2,306.42 | +29.86% | 1.426× |
| measure | warm | 3,279.51 | 2,176.33 | +33.64% | 1.507× |
| weave-composable-api | cold | 6,153.47 | 3,178.40 | +48.35% | 1.936× |
| weave-composable-api | warm | 5,937.40 | 3,109.04 | +47.64% | 1.910× |

## Raw samples and diagnostic evidence

| Package | Cold ms (rc) | Warm ms (rc) | Warm MAD (successful only) | Raw evidence |
|---|---|---|---:|---|
| ecom | 18,551.85 (0) | 3,685.86 (0), 4,097.18 (0), 3,797.33 (0) | 111.47 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/ecom/) |
| cli | 2,226.10 (0) | 2,023.33 (0), 2,139.82 (0), 1,996.21 (0) | 27.12 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/cli/) |
| http | 2,128.54 (0) | 1,974.60 (0), 1,973.96 (0), 2,053.73 (0) | 0.65 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/http/) |
| hypothesis | 5,709.37 (0) | 2,719.69 (0), 2,758.23 (0), 2,759.93 (0) | 1.70 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/hypothesis/) |
| measure | 2,306.42 (0) | 2,206.96 (0), 2,176.33 (0), 2,169.84 (0) | 6.49 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/measure/) |
| testkit | 1,605.36 (0) | 1,562.42 (0), 1,788.16 (0), 1,568.73 (0) | 6.31 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/testkit/) |
| nanoid | 1,340.97 (65) | 1,264.92 (65), 1,298.00 (65), 1,241.99 (65) | — | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/nanoid/) |
| uuid | 1,497.05 (0) | 1,312.94 (0), 1,288.62 (0), 1,273.46 (0) | 15.16 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/uuid/) |
| slotmap | 1,459.23 (0) | 1,446.93 (0), 1,276.66 (0), 1,246.39 (0) | 30.26 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/slotmap/) |
| weave | 5,950.91 (0) | 3,577.22 (0), 3,402.39 (0), 3,378.52 (0) | 23.87 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/weave/) |
| weave-composable-api | 3,178.40 (0) | 3,109.04 (0), 3,053.05 (0), 3,253.71 (0) | 55.99 | [JSON and stdout/stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/weave-composable-api/) |

**Successful commands:** 40/44.

### Diagnostics for non-zero commands

- nanoid, cold 1, exit 65: [stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/nanoid/nanoid/state-cold-01.stderr.log) — context: while building `nanoid`; phase: semantic analysis
- nanoid, warm 1, exit 65: [stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/nanoid/nanoid/state-warm-01.stderr.log) — context: while building `nanoid`; phase: semantic analysis
- nanoid, warm 2, exit 65: [stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/nanoid/nanoid/state-warm-02.stderr.log) — context: while building `nanoid`; phase: semantic analysis
- nanoid, warm 3, exit 65: [stderr](../../../../plans/archon-check-performance-qualification/evidence/2026-12-08-expanded-release-check/matrix/nanoid/nanoid/state-warm-03.stderr.log) — context: while building `nanoid`; phase: semantic analysis

## Interpretation

- Cold Ecom includes path dependency rebuild/admission work; historical baseline did not clear all package-local state. Do not infer a cold regression from these two protocols without a matched A/B.
- Nanoid still exits 65 in all four samples: `associated.generic.underconstrained` at `packages/nanoid/src/generator.telos:36:20` (`if _default == None {`). The diagnostic identifies `ExactCase<Option::None, Option<T>>` as underconstrained. The previous baseline also recorded exit 65 during semantic analysis, but does not establish that the earlier diagnostic was identical. No successful-check speedup is claimed for nanoid.
- All ten previously passing packages remain passing and have lower warm medians; reductions range from 53.54% (slotmap) to 87.88% (weave-composable-api). WCA is 47.64% faster in warm checks versus the more recent ACQ-004 release certification.
- New optimized build completed in 13m 45s, excluded from check timing.
- Warm historical comparisons include the cumulative compiler changes since the previous log. The ACQ-004 comparison is more recent for its four workloads. Neither isolates an individual optimization.
- Full release regression suite is outside this timing-only exercise. No commit/push and no deletion of existing compiler incremental targets.
