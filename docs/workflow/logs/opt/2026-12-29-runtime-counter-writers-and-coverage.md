# Runtime counters distinguish observed work from missing instrumentation

2026-12-29 UTC · [Runtime Priority 0](../../plans/optimization/runtime/next/priority-0/measurement-record.md#what-the-probes-mean) · STRUCTURAL_VERIFIED

The run used `candidate/foundational-consolidation-20261216` over `201284b75064508405a0c8715d63218a615f0d39`. The [source inventory](../../plans/optimization/runtime/next/priority-0/audit.txt), [patch](../../plans/optimization/runtime/next/priority-0/implementation.patch.gz) and [binary hashes](../../plans/optimization/runtime/next/priority-0/analysis.txt) identify the measured instrumentation.

## Correction

Thirty of 80 reviewed fields lacked a writer. A zero could mask an active path. The [VM counters](../../../../telos-core/src/vm/runtime_counters.rs) now collect events at the owning operation. The report separates guest allocations, collection work, call sites, getter provenance, transfers, sends and physical dispatch. Reset follows warmup. Diagnostic builds emit structured data so the guest timer can stay free of observers.

| Metric | Before | After |
|---|---:|---:|
| Reviewed fields with a writer | 50 | 80 |
| Repaired fields with positive evidence | 0 | 27 |
| Repaired fields still lacking a positive observation | 30 | 3 |

## Evidence and limits

[Writer audit](../../plans/optimization/runtime/next/priority-0/writers.csv) · [Positive witnesses](../../plans/optimization/runtime/next/packages/coverage.csv) · [Commands](../../plans/optimization/runtime/next/priority-0/focused.sh) · [Results](../../plans/optimization/runtime/next/priority-0/focused.txt)

Eleven selected counter tests passed with a private test Universe after the [initial strict failures](../../plans/optimization/runtime/next/priority-0/focused-strict.txt). The release guest kept strict loading. On Apple M1 Pro the seven workloads supplied 14 counter windows across two policies, each with three warmups and five measured entries. The [four original rows](../../plans/optimization/runtime/next/priority-0/reconciliation.csv) and [three package rows](../../plans/optimization/runtime/next/packages/reconciliation.csv) balance within each policy. Stress pricing produced one million generated getter calls per 100,000-order batch. The independent site tags distinguish generated bodies from lookalikes.

Bound-method activation, symbolic-rest proxy specialization and live nonlocal returns still need positive witnesses. No latency improvement follows from enabling these counters. Retain separate timing, counter and histogram builds in later experiments.
