# Runtime behavior across packages

**Conformance resolution is the clearest shared opportunity.** It accounts for 18.7–35.1% of main-thread samples across pricing, scanning, cell updates and slot reuse in both policies. The environment predicate dominates pricing but contributes only 2.5–3.4% on cells and slots. For a general runtime change, first test removing repeated identity conversion inside conformance resolution. For a pricing-only change, start with the predicate.

[Implementation sequence](../implementation.md) · [Ecom results](../priority-0/README.md) · [Run log and reproduction](record.md) · [Cross-package sample counts](profile-summary.csv) · [Raw failure records](pilot.jsonl)

## Matched release timings

All three consumers import the original packages by path. They are new checked workloads, with a small test and an assertion inside every timed invocation. They measure the complete loop including those assertions. No package source or library API was changed. One timing executable, one counter build and one histogram build were shared with Ecom. [Consumer and provider digests](artifacts.csv) matched across these three builds for each row.

| Consumer and work per invocation | Supervised median | Unrestricted median | Paired B/A | Bootstrap 95% interval | B faster |
|---|---:|---:|---:|---:|---:|
| [Parse kernel](parse-kernel.telos), 128 scans of 64 digits and a terminator | 38.061 ms | 36.505 ms | 0.9550 | 0.9430–1.0353 | 7/10 |
| [State](state.telos), 4,096 aliased cell replacements | 19.033 ms | 18.779 ms | 0.9887 | 0.9694–1.0296 | 8/10 |
| [Slotmap](slotmap.telos), 256 insert, stale-key, get and remove cycles | 61.309 ms | 60.974 ms | 0.9908 | 0.9764–1.0021 | 7/10 |

Every interval includes 1. The paired medians favor unrestricted execution, but the effect remains uncertain. Keep the large observations. In the [individual pairs](windows.csv) one scan ratio was 0.696 and one cell ratio was 1.727. The two [supervised repeat pairs](aa.jsonl) per row stayed between 0.9987 and 1.0214. This small check cannot bound the outliers in another session.

The [60 policy windows](pairs.jsonl) took 108.18 s wall time, including 11.96 s in measured guest intervals. Each was a separate launch with three warmups and five measured invocations. A is supervised and B unrestricted. [Times and ranges](times.csv) report the median of within-pair ratios, with 20,000 resamples and seed 20261229. The [timer definition](../priority-0/measurement-record.md#design-fixed-before-timing) excludes compilation, loading and warmups. No measured window used the sampler or either diagnostic build.

## Work that survived the inline cache

The following are [supervised counts per invocation](events.csv). The [per-site data](sites.csv) keep VM-local generation and caller IP. Different closures can have the same display name. Aggregate by name only for orientation.

| Workload | Invokes | Hits | Misses | Checks | Environment required | Generated getter frames | Guest allocations | Estimated guest bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Scanner | 8,450 | 8,450 | 0 | 8,454 | 8,323 | 0 | 258 | 10,320 |
| Cell | 4,102 | 4,102 | 0 | 4,107 | 4,103 | 0 | 3 | 120 |
| Slots | 26,417 | 21,801 | 4,616 | 10,528 | 9,754 | 4,359 | 2,061 | 82,440 |

* The [scanner](../../../../../../../packages/parse-kernel/src/text/scan.telos#L78) visits [ByteSet.contains](../../../../../../../packages/parse-kernel/src/core/byte_set.telos#L55) 8,320 times, including a failing membership test on each terminator. That is 65 visits per scan. The final accumulated offset must be 8,192.
* The [cell](../../../../../../../packages/state/src/cells/cell.telos#L26) returns the previous value at each replacement. The alias must observe 4,096 and the old values must sum to 8,386,560. A closed binding reuse count of 4,100 coexists with 4,103 requests for nonempty type binding materialization. A reuse can still involve preparing a recipe or merging an environment.
* [Slotmap](../../../../../../../packages/slotmap/src/slot-map.telos#L93) includes a preliminary insert and removal, then 256 reuses. The old key must stay stale, each removal must return the inserted number, the final length must be zero and the sum 32,640. The 4,616 misses represent 17.5% of ordinary invokes. There were 257 guest closure allocations and 1,335 supervised frame-site rows. These figures cannot distinguish polymorphism from fresh closures, checked sends or other cache exclusions. Instrument the reasons before changing cache width.

## Where dispatch went

| Row | Supervised dispatches | Unrestricted dispatches | Producers skipped | Branches fused | Other difference |
|---|---:|---:|---:|---:|---:|
| Scan | 949,434 | 815,285 | 117,380 | 16,769 | 0 |
| Cell | 131,171 | 102,494 | 24,580 | 4,097 | 0 |
| Slots | 300,605 | 299,315 | 1,028 | 257 | 5 |

The [reconciliation](reconciliation.csv) balances within each policy. Opcode observation inhibits instruction batching. The [wrapper guard](../../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1242) checks execution control separately. In Slotmap, `ListLength` recorded one supervised wrapper denial and one unrestricted elision per invocation. The unrestricted [histogram](opcodes.csv) lost two `InvokeSpecialized` instructions, one `GetSelf`, one `Jump` and one `Return`. That accounts for five instructions beyond the 1,285 saved by batching. Each policy's own histogram minus its physical dispatches, bypassed inputs and fused branches leaves zero. The 21.9% reduction in cell dispatches produced an inconclusive 1.1% paired time difference.

## CPU evidence that changes the order

Separate diagnostic runs lengthened only the loop count to obtain one second of main-thread samples inside the guest interval. The pricing row uses the original scale. Each entry below is a percentage of **that row and policy's samples**, supervised then unrestricted. [Raw counts](profile-summary.csv) preserve the denominators. [The summary script](profile-summary.py) checks the capture margins, registrations and paired diagnostic artifacts. Each row has one capture per policy. These observations identify where to investigate and carry no confidence interval.

| Workload | Samples | Predicate | Conformance resolution | Either typing path | Selected clones outside both | Allocator anywhere |
|---|---:|---:|---:|---:|---:|---:|
| [Pricing](../priority-0/stack-work.csv) | 638 / 807 | 53.3 / 50.9 | 18.7 / 19.3 | 71.9 / 70.3 | 0 / 0 | 13.3 / 14.6 |
| [Scan](profiles/scan/stack-work.csv) | 639 / 822 | 14.1 / 18.9 | 35.1 / 35.0 | 49.1 / 53.9 | 0 / 0.2 | 22.7 / 24.1 |
| [Cell](profiles/cell/stack-work.csv) | 644 / 817 | 2.5 / 2.6 | 30.9 / 32.9 | 33.4 / 35.5 | 19.7 / 19.2 | 39.4 / 40.6 |
| [Slots](profiles/slots/stack-work.csv) | 821 / 813 | 3.0 / 3.4 | 21.6 / 22.6 | 24.6 / 26.1 | 18.5 / 18.5 | 37.3 / 37.8 |

A stack counts once in the union of both typing paths. Clone counts combine `StableTypeParameterOwnerRef`, `RuntimeTypeEnvironment` and `RuntimeCallEnvironmentRecipe` clone symbols and exclude stacks already in either typing path. Allocator symbols include system allocation, reallocation and free operations and can overlap every other column. They measure sample presence, with no allocation count or byte estimate. The cell workload makes the distinction important. Three guest allocations can accompany frequent host allocations. Start with an allocation profile by call stack and a count of identical environments re-interned.

On the scanner, `value_receiver_runtime_type` appears outside both typing paths in 15.5% and 16.8% of stacks. Examine exact case reification for the digit set after profiling the per-site receiver mix. In every profile `callable_generic_evidence` alone appears on about 8–13% of stacks, all within the resolution subtree. Prioritize reuse of the canonical callable layout after checking the smaller identity conversion change. Retain checks that depend on the actual receiver, projection or caller.

The [counter coverage ledger](coverage.csv) now has affirmative evidence for **27 of 30** repaired fields. Slotmap records one native reentry per invocation in each policy. Bound-method activation, symbolic-rest proxy specialization and live nonlocal returns still lack a positive observation. These remain verification work.

[Raw counts](diagnostic-count.jsonl) · [Raw histograms](diagnostic-mix.jsonl) · [Adjacent pairs](adjacent.csv) · [Additional package attempts](record.md#what-failed-before-execution) · [Source and test results](record.md#correctness-checks)
