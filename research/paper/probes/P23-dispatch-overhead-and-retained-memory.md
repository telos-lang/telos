# P23 — Steady-state dispatch, publication recovery, and memory

**Status:** NOT RUN. Requires completed world capture and production dispatch paths.

## Questions

What does per-send capture cost when no update occurs? What happens immediately after publication? How much old behavior remains resident under long-lived frames and frozen handles? These are separate measurements; one aggregate benchmark score cannot answer them.

## Workloads and baselines

Measure ordinary one-arm calls, conditional one-arm calls, multi-arm calls with discriminating arguments, monomorphic/polymorphic/megamorphic receivers, nested sends, module functions, trait witnesses, and reflection/proxy activation where supported. Include argument-evaluation work to avoid interpreting an empty-call microbenchmark as application overhead. Preserve equivalent computation and prevent dead-code elimination with observable checksums outside timed sections.

Compare the same runtime build/configuration with capture enabled and a documented no-update reference path. Add a conservative frozen-visibility variant only with its semantic difference stated. Separate optimized guarded and unguarded bindings; do not disable optimization only for the baseline. Include a no-publication run, rare updates, bursts, and continuous compatible updates.

Measure warmed allocations per send, target correctness, throughput, per-publication commit pause, cache recovery curve, and steady-state cache size. The proposed no-allocation warm selection claim requires an allocation counter covering the full relevant path; absence of a visible GC pause is not proof of zero allocations.

For memory, vary the number and lifetime of retained worlds, frames, exact methods, family snapshots, proxies, and native callbacks. Distinguish shared immutable bytes, candidate-private bytes, current-world bytes, retired-but-reachable bytes, and unreachable-not-yet-collected bytes. Measure after controlled collection boundaries and report the retention policy. An intentionally live handle is not a leak; a strong cache retaining dead worlds may be.

## Controls and evidence

P15 establishes cache correctness before performance comparison; P17 establishes lifetime behavior. Save target traces from untimed correctness runs, build flags, revision, machine configuration, warmup policy, raw samples, allocation counters, and memory time series. Instrumentation overhead should be measured or disabled in timing runs with separately established semantic coverage.

## Interpretation

Use process-level independent repetitions and fixed stopping rules from P24. A suggested 5% warm-send overhead budget is a provisional engineering goal; it is neither a safety threshold nor a fact supplied by the paper. Report the confidence interval around the effect, not only whether a point estimate crosses 5%. Retained memory and worst-case latency may overturn a favorable throughput result. Unsupported paths stay unavailable and must not disappear from the workload table.
