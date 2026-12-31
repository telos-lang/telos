# Package execution probes identify a shared conformance cost

2026-12-29 UTC · [Runtime Priority 0 package extension](../../plans/optimization/runtime/next/packages/README.md) · MEASURED_VERIFIED for three consumers

The campaign used `candidate/foundational-consolidation-20261216` over `201284b75064508405a0c8715d63218a615f0d39` and the [same three executables](../../plans/optimization/runtime/next/packages/analysis.txt) as Ecom. The [manifest](../../plans/optimization/runtime/next/packages/time-start.json) records provider inputs, consumer code and Universe. [Artifact checks](../../plans/optimization/runtime/next/packages/artifacts.csv) bind the same guest to each observation mode.

## Why the order changed

Pricing made method classification look dominant. Three independent consumers exercise text scanning, aliased mutation and stale-key handling through real package boundaries. Each has a selected test plus an assertion inside the timed loop. None requires a provider code change.

| Consumer | Supervised median | Unrestricted median | Paired ratio and 95% interval |
|---|---:|---:|---:|
| Parse kernel, 128 scans | 38.061 ms | 36.505 ms | 0.9550 [0.9430, 1.0353] |
| State, 4,096 replacements | 19.033 ms | 18.779 ms | 0.9887 [0.9694, 1.0296] |
| Slotmap, 256 cycles | 61.309 ms | 60.974 ms | 0.9908 [0.9764, 1.0021] |

The [release run](../../plans/optimization/runtime/next/packages/record.md#replay) used Apple M1 Pro, ten alternating policy pairs and two supervised repeat pairs per consumer. Each process warmed up three times and measured five direct entries. [All three consumer tests passed](../../plans/optimization/runtime/next/packages/tests.jsonl). [Raw pairs](../../plans/optimization/runtime/next/packages/pairs.jsonl) and [statistics](../../plans/optimization/runtime/next/packages/times.csv) show no clear policy winner.

[Profiles across four workloads](../../plans/optimization/runtime/next/packages/profile-summary.csv) put conformance resolution on 18.7–35.1% of sampled stacks. Method classification represented only 2.5–3.4% in State and Slotmap. This moved [local callable identity reuse](2026-12-29-runtime-callable-identity-reuse.md) ahead of a pricing-specific change. The [cross-runtime review](../../plans/optimization/runtime/next/runtime-research.md) grounds later experiments in explicit authority, guarded specialization and preservation of execution controls.

## Limits

[URI and Numerics](../../plans/optimization/runtime/next/packages/record.md#what-failed-before-execution) failed before timing. The original State integration stopped before its test. Slotmap selected zero cases in its original run. The [two isolated checks](../../plans/optimization/runtime/next/packages/isolated.jsonl) each passed one selected test. They cannot certify the original suites. Keep failures distinct from slow execution. Revisit the workload mix after admission is repaired independently.
