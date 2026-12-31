# Conformance resolution reuses one callable identity

2026-12-29 UTC · [Runtime Priority 1](../../plans/optimization/runtime/next/priority-1/README.md) · STRUCTURAL_VERIFIED with measured results and an open speed target

The [starting worktree](../../plans/optimization/runtime/next/priority-1/start.txt) was `consolidation-candidate`, branch `candidate/foundational-consolidation-20261216` over `201284b75064508405a0c8715d63218a615f0d39`. The [input comparison](../../plans/optimization/runtime/next/priority-1/candidate.txt) isolates one changed file among 3,398. The [guest inventory](../../plans/optimization/runtime/next/priority-1/artifacts.csv) and [Universe hash](../../plans/optimization/runtime/next/priority-1/guest-inputs.json) identify the benchmark inputs.

## Change and invariants

The [resolver](../../../../telos-core/src/typing/runtime_conformance.rs#L1264) used to decode an identical stable callable at snapshot selection and again for layout construction. The [patch](../../plans/optimization/runtime/next/priority-1/implementation.patch) borrows the first optional value, then consumes it at the old second site. A missing identity still permits a metadata-only projected return. Authority failure, marker obligations, environment validation and layout errors keep their order. Nothing survives the call. No cache, invalidation protocol or artifact change was introduced.

| Resolver conversions per invocation | Before | After | Eliminated |
|---|---:|---:|---:|
| Scan, both modes | 16,646 | 8,323 | 8,323 |
| Generic dispatch, both modes | 0 | 0 | 0 |
| State, both modes | 8,206 | 4,103 | 4,103 |
| Fiscal rounding, both modes | 20,014 | 10,007 | 10,007 |
| Slotmap, supervised | 19,508 | 9,754 | 9,754 |
| Slotmap, unrestricted | 19,506 | 9,753 | 9,753 |
| Enterprise pricing, both modes | 40,000 | 20,000 | 20,000 |
| Stress pricing, both modes | 400,000 | 200,000 | 200,000 |

## Verification and observed timing

The [diagnostic comparison](../../plans/optimization/runtime/next/priority-1/work.md) agreed on 2,521,865 optional identities. VM, site and guest heap counts agreed at fixed policy. [Seven library and three source-denied tests passed](../../plans/optimization/runtime/next/priority-1/check-results.txt). Both binaries passed 85 guest tests and six value checks each. Two new fixture failures and their corrections are in the [replay record](../../plans/optimization/runtime/next/priority-1/replay.md#test-fixtures-and-failures). The original 39-module Ecom package failed Tuple validation in both builds. The three measured Ecom rows used 38 modules with the original benchmark bodies.

Apple M1 Pro, pinned nightly, [ordinary release builds and commands](../../plans/optimization/runtime/next/priority-1/replay.md), no diagnostic counters in timed binaries. Two sessions covered all seven workloads in both policies. Each session used ten adjacent before/after pairs per combination and two before/before pairs. Each launch warmed up three times and measured five direct entries. All 672 processes validated. A shell wrapper error after the final repeat is recorded in [the stop log](../../plans/optimization/runtime/next/priority-1/stop.txt). No optional third run started.

| Paired change in guest time | First | Repeat |
|---|---:|---:|
| Supervised scanning | −7.93% | −4.27% |
| Unrestricted scanning | −7.71% | −6.93% |
| Supervised stress pricing | −5.03% | −3.68% |
| Unrestricted stress pricing | −4.45% | −4.03% |

[All medians, intervals, directions and controls](../../plans/optimization/runtime/next/priority-1/times.csv) · [Process resource comparisons](../../plans/optimization/runtime/next/priority-1/secondary.csv)

The primary supervised scanner interval widened from 0.8335–0.9560 to 0.9375–1.3946. The repeat includes parity. Two slow windows remain in the data. The initial rise in median stress process footprint did not recur. No general speed guarantee or host allocation saving is established. [Planning handoff](../../plans/optimization/runtime/next/planner-handoff.md) records the residual evidence-layout and classification questions. Further implementation is deferred.
