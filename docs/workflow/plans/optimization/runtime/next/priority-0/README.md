# Priority 0 · Ecom execution

[Revised priorities](../README.md) · [Reproduction](measurement-record.md#reproduction) · [Implementation diff](implementation.patch.gz) · [Counter coverage](coverage.csv) · [Full Ecom failure](investigation.md#failure-boundary)

## Release comparison

On this M1 Pro the 100,000-order batch took a median **1.569 s supervised** and **1.549 s unrestricted**. The median within-pair reduction was **1.35%**. Eight of ten pairs favored unrestricted execution. Even here, the observed gap was smaller than the two supervised repeat differences. Disabling control is a policy change. These data give no reason to remove a guest's cancellation or accounting guarantees.

The full 39-module library failed [Tuple projection validation](full-bench.txt) before execution. The measured package contains [38 unchanged modules](without-reports-inputs.csv), including the original Ecom stress registrations. Only the independent report pack module and its two root declarations were omitted in the scratch copy. All 81 retained library tests passed. Both policies passed [separate checked runs](parity.jsonl) for the pricing totals (9,405,000 and 94,050,000 minor units), fiscal sum (8,749,125) and negative rounding ties (−4 and −10). The [investigation](investigation.md) gives the exact failure, reduced inputs, focused checks and remaining compiler work. These results do not certify the full library.

| Registration | Supervised median | Unrestricted median | Median paired B/A | 95% interval | B faster |
|---|---:|---:|---:|---:|---:|
| Generic dispatch, 16,384 leaf calls | 22.818 ms | 22.161 ms | 0.9693 | 0.9101–1.0052 | 7/10 |
| Fiscal rounding, 10k | 75.099 ms | 74.601 ms | 0.9867 | 0.9484–1.0129 | 6/10 |
| Enterprise pricing, 10k | 156.067 ms | 155.370 ms | 0.9937 | 0.9739–1.0021 | 7/10 |
| Stress pricing, 100k | 1,569.041 ms | 1,549.070 ms | 0.9865 | 0.9789–0.9967 | 8/10 |

A is the standard controller. B is unrestricted. Ratios below one favor B. The median of paired ratios can differ from the ratio of the two medians. Only the stress interval excludes one. The other three are inconclusive. The two [A/A repeats](aa.jsonl) per workload varied from 0.957 to 1.346 for the control, 0.762 to 0.982 for fiscal, 0.920 to 1.040 for enterprise pricing and 1.028 to 1.252 for stress. This small noise check warrants a second quiet session before accepting a close optimization.

The [80 policy windows](pairs.jsonl) each ran in a separate process. Each used three warmups, then five measured invocations. The 16 A/A windows ran first. Alternating AB and BA gives five of each order per row. All timing windows used a single [release binary](build-time.txt), the same [Universe](guest-inputs.csv), and stable registration and guest artifact digests per row. Package build, admission, startup and warmup are outside the guest timer. Across the 80 comparison processes the measured intervals totaled 181.56 seconds of 505.46 wall seconds. The residual includes warmups as well as setup. It cannot be assigned to compilation alone.

[Per-pair ratios](windows.csv) · [Summary and confidence intervals](times.csv) · [Protocol and reproduction](measurement-record.md) · [Baseline and controls](investigation.md) · [Host observations](host-timing.txt)

## What a warm send still does

All four rows hit the ordinary inline cache on every counted invoke. A hit still pays for the selected method's entry checks. The [release counters](count.jsonl) give the following counts **per measured invocation**. They agree between policies. Columns count separate events. A source frame can be entered without an ordinary send, and an ordinary send can target a native implementation.

| Workload | Ordinary invokes and hits | Source frames | Generated getters | Environment checks | Required | Live exact Family activations |
|---|---:|---:|---:|---:|---:|---:|
| Generic | 16,389 | 38,235 | 0 | 38,235 | 0 | 0 |
| Fiscal | 60,763 | 55,258 | 45,250 | 55,258 | 10,007 | 0 |
| Enterprise | 120,000 | 120,002 | 100,000 | 120,002 | 20,000 | 10,000 |
| Stress | 1,200,000 | 1,200,002 | 1,000,000 | 1,200,002 | 200,000 | 100,000 |

The [site table](sites.csv) identifies ten generated component reads per pricing order. Eight occur in `apply(_)` and two in `plus(_)`. Fiscal reads the numerator 10,000 times and the denominator 35,250 times. Generated getters are 83.3% and 81.9% of the respective stress and fiscal source frames. Registration tags, three-instruction shape counts, return counts and component read totals agree. No represented read or checked-return frame was counted in these rows. The absence of those events cannot authorize a projection. The environment result is aggregate, so a negative result cannot be assigned to an individual getter.

Each stress invocation also recorded 100,000 exact Family selector decodes and 100,001 method lookups. The exact and acquired activation events describe overlapping work. Heap Data allocations were 30,003 and 300,003 in enterprise and stress. Estimated guest allocations were about 1.2 MB and 12 MB. Across five iterations the averages were 3.2 and 32.6 collections. Fiscal recorded one Data allocation and zero collections. Host allocations are outside those estimates.

## Where the pricing samples landed

[Two separate one-second profiles](investigation.md#sampling-and-uncertainty) of the 100k guest give a reason to prioritize shared method entry. Each row below receives a main-thread stack once, using [this attribution order](stacks.py). Counts for the broader inclusive paths appear in [stack-groups.csv](stack-groups.csv).

| Stack group | Supervised, 638 samples | Unrestricted, 807 samples |
|---|---:|---:|
| Does this method need an environment? | 340 (53.3%) | 411 (50.9%) |
| Resolve runtime conformance after excluding the predicate | 119 (18.7%) | 156 (19.3%) |
| Remaining Family path | 41 (6.4%) | 42 (5.2%) |
| Heap collection | 24 (3.8%) | 32 (4.0%) |
| Remaining invoke and interpreter work, including other small groups | 114 (17.9%) | 166 (20.6%) |

Inside [the predicate](../../../../../../../telos-core/src/typing/runtime_conformance.rs#L2359), **306/340 and 351/411** samples included at least one of four paths. They were lookup of the effective callable definition, selection of a semantic snapshot, declaration metadata lookup and callable identity projection. This union covers 48.0% and 43.5% of all samples. A definition lookup alone appeared on 144 and 173 of these stacks. The [nested counts](stack-paths.csv) overlap. Inside conformance resolution, generic evidence appeared in 56/119 and 64/156 samples and callable identity in 29/119 and 44/156. Measure the duplicate conversion separately from evidence assembly.

Family activation appeared anywhere on 21.2% and 20.1% of stacks. Most of that cost is already counted in the earlier groups. No sample labels a particular Telos getter as the cause of the observed Rust stack. No share here estimates a removable fraction. This pricing evidence favors classification before getter specialization. The [cross-package ranking](../README.md#revised-order) also considers scanning, cell replacement and slot reuse, which put conformance resolution first.

[Partition](stack-partition.csv) · [Individual symbols](stack-symbols.csv) · [Supervised profile](sample-supervised.txt.gz) · [Unrestricted profile](sample-unrestricted.txt.gz)

## Histogram and physical dispatch agree

The [histogram build](build-mix.txt) inhibits batching in both policies. It provides a common instruction inventory. The [counter build](build-count.txt) measures the actual dispatch loop with policy decisions enabled. The [timing build](build-time.txt) includes neither observer. The three binaries loaded the same guest artifact and selected the same registration for each row, as checked in [analysis.txt](analysis.txt).

| Per invocation | Histogram, either policy | Physical supervised | Physical unrestricted | Producers bypassed in B | Branches fused in B | Difference left |
|---|---:|---:|---:|---:|---:|---:|
| Generic | 229,417 | 229,417 | 229,416 | 0 | 1 | 0 |
| Fiscal | 1,168,484 | 1,168,484 | 1,017,714 | 120,768 | 30,002 | 0 |
| Enterprise | 950,041 | 950,041 | 870,038 | 60,002 | 20,001 | 0 |
| Stress | 9,500,041 | 9,500,041 | 8,700,038 | 600,002 | 200,001 | 0 |

Supervised execution denied all 400,001 stress transform heads at the controller. Unrestricted execution applied all of them. The reductions were 8.42% of dispatch iterations for pricing stress and 12.90% for fiscal. This comparison also changes control checks. It cannot isolate the cost or benefit of those transforms. The dispatch reduction greatly exceeds the observed timing difference.

The fixed labels now separate 30,000 fiscal `IsVariant` operations from a single `ConstructData` and 45,250 `GetDataComponent` reads. Both adjacent pairs in `GetLocal → GetDataComponent → Return` occur 45,250 times in fiscal and 1,000,000 times in stress. The corresponding pushes and returns also balance. The [eight comparisons](reconciliation.csv) leave zero unexplained instructions.

[All events](events.csv) · [Opcodes](opcodes.csv) · [Reported adjacent pairs](adjacent.csv) · [Raw histograms](mix.jsonl) · [Raw counters](count.jsonl) · [Analysis script](analyze.py) · [Final checks](verification.txt)
