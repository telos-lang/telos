# Allocation and stack retention

[Design index](../README.md) · 41 · Proposed contract

## Optimize the cost that dominates the workload

A direct stack exchange, an asynchronous computation and an invocation of a completion observer are different units of work. Profile them separately. On the current [runToTerminal path](../../../../../packages/universe/src/concurrency/future.telos#L212), the action has a terminal observer. [enqueue_completion_observer](../../../../../telos-core/src/vm/dispatch.rs#L1995) creates a fresh fiber for that observer. Count these two sites independently. A million created fibers says nothing about the number alive at once.

| Candidate | Expected advantage | Cost or falsifier |
|---|---|---|
| Disjoint hot and diagnostic fields | Reduce memory touched by each switch and shallow parked execution | Extra indirection may penalize frequent diagnostics. Measure size, cache behavior and allocations. |
| Release excess capacity after exceptional depth | Reduce retention after one deep call followed by a long shallow wait | Shrinking on every pause can copy frames repeatedly. Track regrowth and peak demand. |
| Keep ordinary stacks growable | Cheap initial shallow execution | Geometric slack may dominate retained memory for some depth distributions. |
| Specialized internal settlement item | Avoid a fresh execution for a state transition with no guest call | Inline delivery can break order or failure isolation. Require the [equivalence test](42-fast-path.md). |
| Embedded single waiter and lazy overflow | Save a list allocation for one listener | More complicated detach, second-listener and callback-reentry paths |
| More precise parked stack tracing | Avoid retaining values in provably dead slots | Requires trustworthy liveness information and coverage of every control destination |

## Measurement before representation changes

Report bytes for the arena object, allocated stack and frame capacity, pending control records, open cells, capture storage and retained user payloads. Use both a shared payload and an independent payload per task. Do not bill the same shared object once per waiter. Report heap live bytes after collection alongside process memory, because unused allocator pages can remain resident.

For an illustrative budget, retaining 1 KiB per pending computation across 100,000 waits uses about 97.7 MiB before shared runtime costs. This estimate illustrates the arithmetic. The actual footprint still needs measurement.

The [fiber pool](../../../../../telos-core/src/vm/mod.rs#L645) is disabled by default after a negative historical result. The [presizing experiment](../../../../../docs/perf/history/vm-optimization/negative-presize-fiber-vecs.md) also recorded a regression. Reopening either requires a current profile showing a changed mechanism. Measure both churn and held-park populations. A speedup caused by retaining dead stacks cannot pass.

## Decision gate

Preserve O(1) storage exchange with respect to frame depth. Target zero further heap allocations for a warmed direct raw handoff with sufficient capacity, tracing disabled and no exceptional pending control. Measure visible handle issuance separately and count it in total execution costs. A cheaper internal token cannot weaken stale-right rejection. Require [root safety](../execution/12-roots.md), [runtime evidence](../typing/16-runtime-evidence.md) and matched [measurement](43-measurement.md) before adopting a layout.
