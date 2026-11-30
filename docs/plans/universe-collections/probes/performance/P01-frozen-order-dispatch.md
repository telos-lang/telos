# P01 — frozen ordered-dispatch cost

- Status: PROPOSED
- Owner / date: implementation agent / 2026-11-30
- Subsystem / relevant implementation ticket: C01 + C05
- Mechanism and source seam: `FrozenOrder<K>` over generalized frozen bilateral dispatch.
- Hypothesis and falsifying outcome: retaining/materializing Ord evidence once materially reduces comparison dispatch cost versus ordinary live `<=>` in hot collection loops. Falsified if frozen invocation is not faster or regresses materially after warmup.
- Workload / input / expected output: repeated Int and user-defined-key comparisons, both direct-only and reflected-capable; identical Ordering sequence.
- Baseline: ordinary source `left <=> right`.
- Candidate: `FrozenOrder<K>.compare(left,right)` using retained RuntimeConformanceSlot + DispatchWorld.
- Correctness gate: every result matches ordinary W1 semantics; W2 publication tests separately establish intended frozen behavior.
- Negative control: a body doing equivalent loop arithmetic without comparison.
- Metrics: ns/compare, VM opcodes/compare, dispatch activations/compare, allocations/compare, inline-cache events.
- Sample policy: docs/perf/METHODOLOGY.md matched paired runs; at least 7 rounds after warmup.

## Cases

| Case | K | candidate shape | purpose |
| --- | --- | --- | --- |
| P01-A | Int | direct proven/native | lower-bound overhead |
| P01-B | user data | conformance callable | source witness |
| P01-C | generic forwarded K |= Ord | RuntimeConformanceSlot forwarded | generic evidence |
| P01-D | typed route | frozen route head/arms | routing overhead |
| P01-E | reflected-capable subclass | residual reflected lookup | bilateral preference |

## Required counters

- frozen capability materializations;
- comparisons;
- proven candidate activations;
- residual captured-world lookups;
- reflected-preference decisions;
- private declines.

## Decision

Do not optimize BTree node search around a comparison cost estimate. Use this probe to determine the actual cost regime first.
