# Runtime benchmark driver isolates execution policy in Ecom

2026-12-29 UTC · [Runtime Priority 0](../../plans/optimization/runtime/next/priority-0/README.md) · MEASURED_VERIFIED for the admitted workloads

The baseline used `candidate/foundational-consolidation-20261216` over `201284b75064508405a0c8715d63218a615f0d39`. [Source changes](../../plans/optimization/runtime/next/priority-0/edits.csv), [release executable](../../plans/optimization/runtime/next/priority-0/build-time.txt) and [guest hashes](../../plans/optimization/runtime/next/priority-0/guest-inputs.csv) identify this working copy.

## What the driver isolates

A command stopwatch includes package preparation, startup and warmup. [Archon](../../../../archon/src/cli.rs) gained an opt-in benchmark control selector and a registration marker under `runtime-bench-driver`. The ordinary policy retains supervision. The unrestricted measurement requires the explicit benchmark setting. The [driver checks](../../plans/optimization/runtime/next/priority-0/guards.jsonl) exercise selection outside the timing comparison. Sampling, counters and histograms use separate processes.

## Release baseline

On Apple M1 Pro, the [recorded commands](../../plans/optimization/runtime/next/priority-0/measurement-record.md#reproduction) ran 10 matched pairs and two same-binary repeat pairs per row. Each fresh process ran three warmups and five measured entries. The table reports median guest milliseconds and the 95% bootstrap interval for the within-pair unrestricted/supervised ratio. These columns compare policies in the same executable.

| Work per invocation | Supervised | Unrestricted | Paired ratio and interval |
|---|---:|---:|---:|
| Generic dispatch, 16,384 calls | 22.818 | 22.161 | 0.9693 [0.9101, 1.0052] |
| Fiscal rounding, 10,000 | 75.099 | 74.601 | 0.9867 [0.9484, 1.0129] |
| Enterprise pricing, 10,000 | 156.067 | 155.370 | 0.9937 [0.9739, 1.0021] |
| Stress pricing, 100,000 | 1,569.041 | 1,549.070 | 0.9865 [0.9789, 0.9967] |

[Observed pairs](../../plans/optimization/runtime/next/priority-0/pairs.jsonl) · [Repeats](../../plans/optimization/runtime/next/priority-0/aa.jsonl) · [Statistics](../../plans/optimization/runtime/next/priority-0/times.csv)

The 1.35% stress difference was smaller than the supervised repeat differences. Retain accounting and cancellation. The pricing profile instead points to repeated method classification.

## Admission limits

[Full Ecom](../../plans/optimization/runtime/next/priority-0/investigation.md#failure-boundary) failed Tuple projection validation before execution. The scratch package omitted the independent report module and its root declarations. It kept 38 modules and all three original benchmark bodies. All 81 retained library tests passed. [Separate assertions](../../plans/optimization/runtime/next/priority-0/parity.jsonl) verified pricing totals, the fiscal sum and negative ties in both policies. Use the [later same-policy experiment](2026-12-29-runtime-callable-identity-reuse.md) to assess a code change.
