# Priority 1 results for callable identity reuse

**Implemented and focused-tested. The work reduction is verified. The primary speed target remains open.** [Conformance resolution](../../../../../../../telos-core/src/typing/runtime_conformance.rs#L1264) projects a stable callable once and consumes the optional identity only at layout construction. That halves the conversions in this resolver on six workloads. The generic dispatch control never entered it. No new cache, runtime field, policy exception or artifact format was introduced.

[Work counts and profiles](work.md) · [Scoped patch](implementation.patch) · [Design](protocol.md) · [Replay and failure history](replay.md) · [Verification](check-results.txt) · [Planner handoff](../planner-handoff.md) · [Achievement log](../../../../../logs/opt/2026-12-29-runtime-callable-identity-reuse.md)

## Same-policy release comparison

On the Apple M1 Pro the primary supervised scanner took **7.93% less time in the first session and 4.27% less in the second**, using the median of paired changes. The second interval includes parity. Two candidate windows in the [repeat](repeat.jsonl) took 69.307 and 71.470 ms against 38.166 and 38.394 ms in their matched baselines. Both ran candidate first. No observation was discarded. The cause of those spikes is unknown. Supervised scanning was faster in 16 of 20 pairs. The [predefined target](../implementation.md#what-would-count-as-progress) needs two quiet sessions with intervals below 1. It was not met.

Each cell with an arrow shows separate before and after medians in milliseconds per invocation. The percent is the median change within matched pairs. Intervals are 95% bootstrap intervals for after divided by before. A ratio below 1 favors reuse. Each win means the candidate used less time than the original in that pair. No modes or workloads are averaged together.

| Workload | Mode | First, ms | Change | Ratio interval | Wins | Repeat, ms | Change | Ratio interval | Wins |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Parse kernel | supervised | 40.352 → 37.255 | -7.93% | 0.8335–0.9560 | 9/10 | 38.614 → 36.969 | -4.27% | 0.9375–1.3946 | 7/10 |
| Parse kernel | unrestricted | 38.201 → 35.502 | -7.71% | 0.8810–0.9422 | 10/10 | 37.370 → 35.046 | -6.93% | 0.9251–0.9414 | 9/10 |
| Generic dispatch | supervised | 23.995 → 23.405 | -0.65% | 0.9362–1.6092 | 5/10 | 22.606 → 22.499 | +0.10% | 0.9857–1.0077 | 4/10 |
| Generic dispatch | unrestricted | 22.770 → 23.665 | +0.43% | 0.9868–1.0667 | 5/10 | 22.515 → 22.638 | +0.40% | 0.9809–1.0130 | 4/10 |
| State | supervised | 19.333 → 18.513 | -4.65% | 0.8318–0.9826 | 9/10 | 19.315 → 18.183 | -6.09% | 0.9280–0.9536 | 10/10 |
| State | unrestricted | 19.273 → 18.234 | -4.61% | 0.9074–1.0538 | 7/10 | 19.147 → 18.043 | -6.05% | 0.9291–0.9596 | 10/10 |
| Fiscal | supervised | 77.396 → 75.994 | -3.89% | 0.8753–0.9995 | 8/10 | 76.512 → 73.614 | -3.89% | 0.9439–0.9766 | 10/10 |
| Fiscal | unrestricted | 76.382 → 74.514 | -3.61% | 0.9195–1.0081 | 8/10 | 75.111 → 71.908 | -3.75% | 0.9481–0.9683 | 10/10 |
| Slotmap | supervised | 63.912 → 61.348 | -3.68% | 0.8915–0.9793 | 9/10 | 63.252 → 60.769 | -3.48% | 0.9447–0.9716 | 9/10 |
| Slotmap | unrestricted | 64.395 → 61.114 | -3.43% | 0.9370–1.0360 | 8/10 | 63.422 → 60.838 | -3.40% | 0.9448–1.0105 | 8/10 |
| Enterprise | supervised | 167.585 → 155.149 | -5.56% | 0.8510–0.9806 | 9/10 | 153.819 → 148.624 | -3.85% | 0.9558–0.9730 | 10/10 |
| Enterprise | unrestricted | 165.125 → 163.857 | -1.08% | 0.9231–1.1550 | 6/10 | 152.294 → 147.664 | -3.54% | 0.9404–0.9739 | 9/10 |
| Stress | supervised | 1,604.021 → 1,514.779 | -5.03% | 0.9179–0.9626 | 9/10 | 1,553.668 → 1,489.589 | -3.68% | 0.9534–0.9766 | 10/10 |
| Stress | unrestricted | 1,624.246 → 1,511.145 | -4.45% | 0.9104–1.0037 | 7/10 | 1,529.336 → 1,492.366 | -4.03% | 0.9498–0.9818 | 10/10 |

Every exposed row had a lower paired median under both policies in both sessions. Generic dispatch ranged from −0.65% to +0.43%, with all four intervals crossing parity. No control had a paired median slowdown over 2% or an interval wholly above 1. This comparison cannot exclude smaller regressions or a change on unmeasured paths. For instance, unrestricted scanning was faster in 19 of 20 pairs, but one repeat A/A difference reached 8.38%. That exceeds its second-session treatment difference.

### What was measured

The [Cargo baseline](build-before.txt) and [candidate](build-after.txt) builds used the same frozen directory, flags and release profile. The [manifest comparison](candidate.txt) found one changed file out of 3,398, including its test code. The checkout had substantial earlier edits. The patch starts at the pre-change working copy. The [matched guest inventory](artifacts.csv) covers seven registrations across five executable units. All 24 artifact and lock hashes stayed unchanged across timed stages. Each row matched its Priority 0 guest registration, executable and applicable provider hash.

There were 280 before/after pairs and 56 before/before pairs, 672 validated processes in total. Each ran three warmups and five direct timed entries. These are 3,360 measured invocations. The guest timer excludes package work, loading, setup and warmup. [All trials](windows.csv), [per-policy summaries](times.csv) and [per-process resource summaries](resources.csv) retain build order, variation and the separate wall clock. Raw records contain both streams and exact commands.

| Session | Baseline repeat controls | Before and after | Start order |
|---|---|---|---|
| First | [56 processes](aa.jsonl) | [280 processes](pairs.jsonl) | Alternates by policy, row and round |
| Repeat | [56 processes](repeat-aa.jsonl) | [280 processes](repeat.jsonl) | Starting policy and arm reversed at each fixed row and policy |

[Host conditions](host.txt) changed during the first A/A stage. The treatment stages began and ended on AC. Neither session was isolated from other users of this host. Generic dispatch had an unrestricted A/A ratio of 2.4751 in the repeat. [Order and extreme ratios](times.csv) remain available. Do not interpret single windows, or the fastest observed result, as a reliable effect size.

### Memory and timing boundaries

The first stress run's ratio of separate median process footprints rose 6.22% supervised and 8.05% unrestricted. The same observations give paired median changes of −0.27% and +0.18%. The repeat ratios of separate medians changed by +0.11% and −0.07%. Peak resident memory on stress changed by less than 1% in both modes and sessions by either central comparison. The initial increase did not persist. [Secondary measurements](secondary.csv) include both estimators and intervals. The process footprint includes preparation. Rust allocation churn, retained metadata, time to first result, tail latency and isolated VM memory were not measured.

### Correctness and exclusions

[Seven library](focused-lib.txt) and [three source-denied integration tests](focused-core.txt) passed after fixing the two [test setup errors](replay.md#test-fixtures-and-failures). Each release binary passed 85 guest tests, including 81 retained Ecom tests, plus six checked fiscal and pricing windows. [Baseline](test-before.jsonl) and [candidate](test-after.jsonl) test results and [baseline](parity-before.jsonl) and [candidate](parity-after.jsonl) exact totals checks are separate from the timings. The [diagnostic copy](differential-summary.txt) verified 2,521,865 identity comparisons with zero mismatches. See [the work report](work.md) for counters, sample exclusions and the remaining evidence cost.

The [original](full-before.jsonl) and [changed](full-after.jsonl) builds both rejected the full Ecom library at prototype 367, instruction 105, with the same Tuple projection error. All measured Ecom rows retain the original bodies in a scratch copy with 38 of 39 modules. The omitted report module, the earlier URI and Numerics failures, and workspace certification remain outside this result.

### Stop and handoff

The [repeat driver](repeat-progress.txt) completed all 280 treatment processes and wrote both end inventories. I edited the running shell wrapper to add a proposed confirmation stage. After the repeat finished, the shell read a truncated command, `ython3`, and reported command not found. The surrounding job returned 1. The [wrapper at that point](wrapper-at-stop.txt) and [stop record](stop.txt) preserve the incident. I stopped the queued optional confirmation before launch on the planning handoff request. The [analysis](analysis.txt) and [checks](check-results.txt) ran directly on both completed sessions. No third session contributed results. No jobs from this campaign remain active. The [scoped replay](replay-scoped.txt) accounts for [17 unrelated documentation additions](unrelated-additions.txt). All frozen build inputs still matched.

Further implementation is deferred. The [planner handoff](../planner-handoff.md) identifies the authority and lifetime questions to settle before considering layout reuse.
