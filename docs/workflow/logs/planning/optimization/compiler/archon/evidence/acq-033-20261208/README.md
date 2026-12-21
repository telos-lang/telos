# ACQ-033 evidence

Narrow selected-slice.diff against dirty source snapshots at /tmp/telos-acq033.T6h78P/before. parity-test.log: first safe candidate pass; final-parity-test.log: instrumented target-last limitation, redundant two sets measured; independent-prefix-test.log: corrected candidate one set, parity passes. plan-parity-suite.log: 8/8. archon-build.log/version and before/after SHA-256 prove debug candidate and retained previous executable. Original Universe SHA retained and writable copies isolated. Benchmark runs in separate isolated source closure, target and Universe state per arm. No source-body persistence or provider-avoidance claim.

## Isolated Ecom incremental build comparison

Two fresh-process builds per arm; same copied package source closure, original Universe SHA, separate writable Universe/target/state, detailed DEBUG observation, sequential baseline then candidate. One cold and one root-body-edit build per arm. All four succeeded. No competing cargo/rustc/Archon process recorded at either arm start; continuous process monitoring not performed.

| Workload/metric | ACQ-032 | ACQ-033 |
|---|---:|---:|
| Cold build wall ms | 39097.44 | 40261.75 |
| Edited build wall ms | 19844.90 | 18459.67 |
| Edited admission sets | 6 | 5 |
| Edited admission-set total ms | 4735.34 | 3849.91 |
| Edited artifact decodes | 15 | 12 |
| Edited semantic-generation imports | 15 | 12 |
| Edited callable-analysis imports | 16 | 13 |
| Edited callable-analysis import ms | 1527.20 | 1323.69 |
| Edited semantic update ms | 6453.09 | 5626.46 |
| Edited callable body recomputes | 329 | 329 |
| Edited callable body direct reuse | 17 | 17 |

Baseline redundant three-artifact set consumed 837.96 ms. Candidate removed that set and three semantic-generation/analysis imports. Edited wall -6.98%; cold wall +2.98%; admission set time -18.70%. Nested phase times are not additive. This is a measured work reduction with a directional, single-sample debug result, not release qualification. No body-provider elimination. Root Ecom and Measure artifact object digests match in both arms/scenarios; Testkit and Hypothesis object digests differ between compiler binaries already on the cold builds, so full closure byte parity is not established by the benchmark. Cause not isolated; do not assume framework producer provenance explains the difference. The focused same-binary incremental/cold parity tests pass. The first comparison script intentionally asserted whole-closure equality and failed; corrected report retains per-package parity instead of hiding the mismatch. Raw reports and matrix files retained.
