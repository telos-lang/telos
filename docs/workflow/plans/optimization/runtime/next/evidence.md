# Reading the historical Ecom evidence

**Before Priority 0.** This page interprets the old receipts. The [new measurements](priority-0/README.md) use corrected names and [instrumented fields](priority-0/writers.csv). Do not translate new labels with the historical map.

The [execution plan](../execution/README.md) starts from a useful question. Where does a warm order spend time after the first lookup succeeds? Two instrumentation defects change the answer. The original records stay intact. The CSVs here preserve their printed labels alongside the reconstructed operations.

## Read the histogram by index

[Bytecode::index](../../../../../../telos-core/src/bytecode.rs#L1022) assigns a number to each variant. [record](../../../../../../telos-core/src/opcode_stats.rs#L81) increments that bin. [dump and dump_pairs](../../../../../../telos-core/src/opcode_stats.rs#L124) look up each number in `BYTECODE_NAMES`. The old table put `RaiseNonIterableStarOperand` at 78 while the match assigned it 105. All **28 bins from 78 through 105** had the wrong name. [Bytecode::name](../../../../../../telos-core/src/bytecode.rs#L1230) shared the problem. The new [opcode definition](../../../../../../telos-core/src/bytecode.rs#L1017) generates names and numbers together. The interpreter matches the Rust variant itself.

I compared all table positions with all explicit match arms for the [five recorded snapshots](evidence/label-audit.csv). Each has contiguous, unique indices and the same [28 mismatches](evidence/label-map.csv), including `7c441349ce` and `c934dd3a5` on either side of the old campaign. The working copy has 185 variants, HEAD has 171. The evidence identifies base commits plus local changes. The original instrumented binaries were unavailable here, so reconstruction assumes their mapping matched these sources.

For each displayed label in [rank 0](../../../../logs/planning/optimization/program/evidence/post-weave/rank-00-opt.compile.qualification-baseline-opt.runtime.ecom-attribution.md), find its unique position in the old names array and invert the indexed match at that position. Apply the same operation independently to each side of a pair. The [51 histogram rows](evidence/rank-00-opcodes.csv) still sum to 9,800,195 and 10,267,240 instructions respectively. The [40 pair rows](evidence/rank-00-pairs.csv) cover only the published top pairs. Their line numbers refer to the original receipt. Both windows cover five invocations of 10,000 loop items each, including setup.

| Printed at rank 0 | Inferred operation | Pricing count | Fiscal count | Interpretation |
|---|---|---:|---:|---|
| `ConstructData` | `GetDataComponent` | 500,000 | 226,250 | 10 and 4.525 reads per item |
| `LoadDataSingleton` | `ConstructData` | 150,015 | 5 | Three constructions per order plus setup, one per fiscal batch |
| `MakeResolvedBoundMethod` | `InvokeResolvedAssociated` | 5 | 0 | No evidence of a frozen method here |
| `MakeFamily` | `MakeFamily` | 5 | 0 | One acquisition per batch. Activation still needs attribution |
| `InvokeAssociatedFamilyPack` | `IsVariant` | 0 | 150,000 | Three variant tests per fiscal item |
| `FinalizeEnum` | `LoadVariantSingleton` | 0 | 50,000 | Consistent with the rounding argument |

[Rank 10](../../../../logs/planning/optimization/program/evidence/post-weave/rank-10-opt.call.predecoded-call-sites-slices-bcd.md) independently reports exactly those component read counts and guest Data allocations. That corroborates the mapping for these workloads. Construction and heap allocation can diverge for other layouts or singletons. The fiscal pack rationale in [rank 16](../../../../logs/planning/optimization/program/evidence/post-weave/rank-16-opt.call.bound-exact-call-fast-path-check.md) no longer supports a hot pack path. Its code cleanup can stand on its own.

## The repeated work looks like getter calls

Every counted `GetDataComponent` in both old windows has an adjacent `GetLocal` before it and `Return` after it. Both pair counts equal the total number of reads. This matches the [generated getter body](../../../../../../telos-core/src/vm/data.rs#L118), though the histogram cannot identify the callable, the local number or its authority. These reads account for **83.3% of pricing Returns** (500,000 / 600,010) and **81.9% of fiscal Returns** (226,250 / 276,290). These are fractions of opcode counts. They say nothing directly about CPU share.

The current guest source independently explains the pattern.

- [Pricing](../../../../../../examples/ecom/src/stress.telos#L8) takes the full [DiscountPolicy.apply](../../../../../../examples/ecom/src/policies.telos#L10) path for these inputs. Reading `amount.minorUnits` three times, `minimum` once, its `minorUnits` once and `basisPoints` three times gives eight. [Money.plus](../../../../../../examples/ecom/src/foundation.telos#L58) adds two. Input, discounted result and accumulated sum account for three Money constructions.
- [Rate.apply](../../../../../../examples/ecom/src/fiscal.telos#L50) uses 1750/10000 reduced to 7/40. It reads the numerator once and denominator for the quotient, remainder and first HalfEven comparison. Remainders cycle through 0 to 39. For 21 of 40 values the second comparison runs. That gives `4 + 21/40 = 4.525` reads per item. There are 250 ties in 10,000 items. The [fiscal benchmark](../../../../../../examples/ecom/src/stress.telos#L38) runs only nonnegative inputs despite its name.

If each three-instruction body came from one substitutable, plain getter and its send became a single direct projection, the simple model removes three dispatches per call. That is 1,500,000 / 9,800,195 (15.3%) and 678,750 / 10,267,240 (6.6%) of those historical dispatches, plus work inside call entry and return. A fused producer, direct lowering already present today, a checked boundary or a different method can change the saving. [Measure the actual site split](getters.md) before using this estimate. Never add these savings to a proposal that optimizes the same calls.

## Which old zeros were inconclusive

The [counter audit](evidence/counter-audit.csv) covers 80 fields across eight groups in [runtime_counters.rs](../../../../../../telos-core/src/vm/runtime_counters.rs). It matches `vm_counter!` field paths and direct counter writes in `telos-core/src` against the declarations and `dump_summary`. A second field-name search checked missing writers. This is a source inventory. It excludes the separate string, tuple and intrinsic groups. A writer site alone does not establish coverage.

| Finding before the repair | Consequence for old reports |
|---|---|
| 30 fields have no identified writer, including all eight callable fields | `exact_fam=0` and `bound=0` cannot choose a target. The four activation fields also appear only as declarations and summary reads at `c934dd3a5`. |
| Source pushes and returns lack writers. Dispatch iterations and native activations have them | Use a positive source-call control before computing activations per item. A native gateway and the source callee can both execute. |
| `gc_collections` and `gc_total_ns` lack writers | Rank 0 has 17 pricing safepoint collections requested and zero reported GC runs. Count completed collections at the collector and label their cause. |
| [Heap insertion](../../../../../../telos-core/src/heap/mod.rs#L365) populates descriptor counts, which the summary omits | Export the existing counts by declaration. Guest insertions exclude Rust temporaries and retained capacity changes. |
| [Component handlers](../../../../../../telos-core/src/vm/dispatch.rs#L6308) increment classification, lookup and mapping together before the helper | Equality between those fields cannot prove the number of internal operations. Check the actual helper or instrument its steps. |
| [invoke_at](../../../../../../telos-core/src/vm/dispatch.rs#L3109) increments before gateways, probes the cache later and can leave through checked Tuple handling | Reconcile paths explicitly. `ic_hit + ic_miss` need not equal attempted invokes. A zero for `send.selector_decode` covers only selected decode sites. |

## Timing history and its limits

These are the published release milliseconds per whole benchmark invocation on `feat/const-data`. The original [status](../execution/STATUS.md) and [rank 18](../../../../logs/planning/optimization/program/evidence/post-weave/rank-18-opt.runtime.numeric-operator-specialization.md) group several changes. [Rank 19](../../../../logs/planning/optimization/program/evidence/post-weave/rank-19-RIF-phaseG-ProductStorage.md) changes both numeric coverage and product storage.

| Historical step | 10k pricing | 100k pricing | 10k fiscal |
|---|---:|---:|---:|
| Rank 0 | 262.10 | 2643.83 | 165.45 |
| Prepared sites and route work | 214.37 | 2128.50 | 125.54 |
| Initial integer lanes | 181.73 | 1749.46 | 98.15 |
| Division, remainder and inline words | 166.28 | 1677.84 | 90.15 |

The last row works out to 16.628 and 16.7784 microseconds per order and 9.015 per fiscal item. It supplies historical scale only. The latest source, workload versions, control policy, code layout and admitted intrinsic catalog need a fresh matched baseline. Retain these counterexamples when prioritizing work.

- [Rank 15](../../../../logs/planning/optimization/program/evidence/post-weave/rank-15-opt.bytecode.interpreter-frame-registerization-slice-a.md) reverted explicit frame indexing after both runs slowed down. A Rust copy expression alone gives no reason to retry.
- [Rank 17](../../../../logs/planning/optimization/program/evidence/post-weave/rank-17-opt.heap.ecom-allocation-gc-pressure-construct-data.md) removed small temporary vectors. Both fiscal samples, 140.01 and 129.14 ms against 125.54 ms, were slower. The first difference is 11.5%. The stated 0.8–2.8% range does not describe all rows. Those runs cannot establish the dominant cause.
- [M6](../intrinsics/M6-EVIDENCE.md) shows an immediate multiplication loop at 826.55 versus 1427.15 ns per loop item in the same binary. The pinned experiment changes coverage, ran with other work active and leaves quiet multi-binary acceptance open. The [current harness](../../../../../../telos-core/examples/number_mul_bench.rs) is named `number_mul_bench`. The two pinned package inventories [differ by 128 numeric sites](evidence/README.md#recheck-writer-coverage-and-numerical-controls). Keep these historical comparisons separate from default execution.

See [measurement](measurement.md) for the additional split between supervised and unrestricted execution and [the decision order](README.md) for how this changes the work.
