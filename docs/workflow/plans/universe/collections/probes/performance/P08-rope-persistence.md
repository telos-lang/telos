# P08 — Rope persistent text structure

- Status: PROPOSED
- Subsystem: pure Telos Rope.
- Hypothesis: balanced chunked Rope avoids quadratic copying and substantially reduces retained-copy cost for persistent large-text edits.

## Baselines

- contiguous String rebuild;
- StringBuilder one-shot construction where applicable.

## Workloads

- append/prepend 16-byte chunks up to 1 MiB;
- concatenate equal-size ropes;
- highly skewed concatenation;
- random 1-KiB insertion/removal in 1/10/100-MiB logical text;
- 1% byte slice;
- full flatten;
- chunk iteration;
- retain every Nth historical version.

## Metrics

- ns/edit;
- nodes allocated/edit;
- strings/bytes copied/edit;
- tree height;
- leaf size distribution;
- retained bytes across versions;
- flatten throughput.

## Correctness

- recursive Rope invariant validator;
- String model equality;
- Unicode boundary fixtures;
- historical versions remain unchanged.

## Tuning

Vary target leaf coalescing thresholds only after the no-coalescing reference is measured.
