# Faster Telos execution

**[Runtime plan after Priority 1](layout-decision.md)** · [Source and lifetime map](layout-authority.md) · [Layout patches](layout-patches.md) · [Correctness matrix](runtime-correctness.md) · [Future commands](runtime-runbook.md) · [Workload plans](runtime-alternatives.md)

The first authorized experiment will [count repeated evidence layouts](layout-census.md) for the same callable and live authority. The plan will keep the existing resolver unless a [bounded candidate](layout-retention.md) clears the correctness, timing and memory gates. The [pricing patch](pricing-classification.md) can proceed independently.

[Priorities 4–8](runtime-trials.md) start with [State and Slotmap allocation](generic-call-entry.md). Each plan names the code to inspect, the first proposed patch, focused regressions, expected work changes and when to stop.

**Further implementation is deferred.** The [planner handoff](planner-handoff.md) records the stopping point. [Priority 1](priority-1/README.md) removed the second identity conversion at every qualifying resolver visit. Six workloads exercised that path. The two release sessions favor the change on those workloads, but the supervised scanner repeat did not clear the speed target. Pricing also needs a separate look at method classification.

[Implementation plan](implementation.md) · [Ecom results](priority-0/README.md) · [Package results](packages/README.md) · [Lessons from other runtimes](runtime-research.md) · [Counter coverage](packages/coverage.csv) · [Verification](verification.md)

This investigation started with [execution](../execution/README.md) in the `consolidation-candidate` worktree on `candidate/foundational-consolidation-20261216` over `201284b75064508405a0c8715d63218a615f0d39`, 2026-12-29. The [initial inventory](evidence/sources.csv), [edited files](priority-0/edits.csv) and [scoped patch](priority-0/implementation.patch.gz) distinguish the instrumentation from the pre-existing working changes. Priority 0 instrumentation and Priority 1 local identity reuse are implemented. All later changes remain proposals.

## What changed the order

1. The [historical review](evidence.md) found a likely getter problem. Priority 0 corrected 28 names without changing any of 185 opcode indices. It added writers for 30 silent counters. The independent site tags and corrected histograms confirm one million generated getter calls per 100k pricing batch.
2. [Pricing profiles](priority-0/README.md#where-the-pricing-samples-landed) put the environment predicate first for Ecom. It accounted for 53.3% of supervised and 50.9% of unrestricted stress samples. Stable metadata operations are common inside that predicate, even with all 1.2 million ordinary invokes hitting their inline cache.
3. [Separate package profiles](packages/README.md#cpu-evidence-that-changes-the-order) changed the general priority. The predicate is only 2.5–3.4% in cell and slot workloads. Conformance resolution, including generic evidence layout work, is substantial across all four. Two mutable workloads show additional cloning of environment and identity data. The scanner spends time constructing exact receiver types.
4. The two campaigns delivered 70 supervised/unrestricted pairs and 14 supervised repeat pairs on seven rows, plus 14 counter and 14 histogram processes. Every physical dispatch difference reconciled within its policy. Across the seven paired timing intervals only pricing stress excluded parity. Its 1.35% median reduction was smaller than both supervised repeat differences. Keep normal supervision intact.

The [full Ecom library](priority-0/investigation.md#failure-boundary) failed Tuple validation. Its scratch copy retained 38 of 39 modules and all three original benchmark bodies. The generic dispatch control and the [Parse kernel, State and Slotmap](packages/record.md) consumers use separate packages. [URI and Numerics](packages/record.md#what-failed-before-execution) could not reach execution. The CPU samples cover pricing stress and longer runs of the three successful package consumers. No weighted application average is justified.

## Recorded work

[Opcode labels](../../../../logs/opt/2026-12-29-runtime-opcode-histogram-labels.md) · [Counter coverage](../../../../logs/opt/2026-12-29-runtime-counter-writers-and-coverage.md) · [Ecom policy baseline](../../../../logs/opt/2026-12-29-runtime-ecom-policy-benchmarks.md) · [Package probes](../../../../logs/opt/2026-12-29-runtime-package-execution-probes.md) · [Callable identity reuse](../../../../logs/opt/2026-12-29-runtime-callable-identity-reuse.md)

## Revised order

| Rank | Experiment | What makes it worth doing |
|---|---|---|
| 1, implemented | [Reuse a conversion within conformance resolution](priority-1/README.md) | 2,521,865 matching identity comparisons. Resolver conversions halved on six workloads. The generic control recorded none. |
| 2 | [Reuse canonical evidence layouts](implementation.md#second-change--stop-repeating-evidence-layout-work) | The same builder appeared on about 8–13% of all samples in each profile. Prove the exact callable and snapshot are still valid. Keep completion and proof live. |
| 3 | [Prepare stable method facts](calls.md#experiment-a-separate-fixed-metadata-from-receiver-evidence) | Highest priority for pricing. Avoid repeated signature, declaration and definition queries. Preserve live receiver and constructor evidence. |
| 4 | [Reduce host allocation in generic entry](generic-call-entry.md) | Roughly 18–20% of cell and slot samples include selected clones outside both typing paths. Measure allocation sites before changing ownership. |
| 5 | [Borrow the exact-case descriptor](scanner-receivers.md) | About 15–17% of scanner samples include receiver type construction outside both typing paths. Preserve the enclosing specialization and exact case. |
| 6 | [Project proven generated getters](getter-projection.md) | A million stress frames, 45,250 fiscal frames and 4,359 slot frames. Reprice the remaining cost after the shared work. Start unrestricted. |
| 7 | [Diagnose Slotmap misses](slotmap-dispatch.md) and [prepare positional Family calls](family-activation.md) separately | 4,616 misses in Slotmap. In pricing, Family accounts for 6.4% and 5.2% of samples after excluding the typing paths. Neither finding warrants a general cache redesign. |
| 8 | [Interpreter](interpreter-trials.md), [allocation](allocation-trials.md) and [numeric execution](numeric-trials.md) | Pick the next residual cost from new profiles. The relevant comparison for an allocation-capped guest includes the [live-heap scan](products.md#the-resource-limited-case). |

For the layout experiment keep supervised scanning as the primary comparison with all six controls. Repeat unrestricted. For later experiments use [the primary named in each plan](runtime-trials.md) and keep the full control set. Include the [current measured uncertainty](priority-1/README.md#same-policy-release-comparison). Each mechanism needs a semantic comparison, a predicted drop in measured work and a new release comparison. The [decision targets](implementation.md#what-would-count-as-progress) give concrete budgets. Overlapping samples and gains cannot be added.

## What to preserve

[Language authority](../../../../../spec/README.md) stays in semantic products. Runtime profiles can prioritize a site but cannot prove one. [World capture](../../../../../spec/lang/dispatch/worlds.md) follows operand evaluation. Live capabilities refresh, captured implementations stay frozen, and an operator retains its own lease. Keep access checks, interception and argument/result checks intact. Preserve generic evidence and reflection. Absence, nonlocal returns and error locations must remain observable in the same way. Every speculative path needs an unchanged fallback before effects. Actual failures cannot be retried as misses.

Derive execution metadata from the same admitted facts for source and [portable execution](../../../../../spec/compiler/telosc.md). New optional accelerators remain local and disposable. Required semantic evidence must fail closed. Preserve stack roots, frame generations, controller observations and scheduler progress. Defer global Value changes, a different collector, general inlining and a native tier until profiles show enough residual cost to justify their wider contracts.

[Evidence and calculations](evidence.md) · [Measurement protocol](measurement.md) · [Getter experiment](getters.md) · [Calls and capabilities](calls.md) · [Interpreter and numerics](interpreter.md) · [Products and heap](products.md) · [Investigation record](evidence/README.md)
