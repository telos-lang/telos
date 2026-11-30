# P03 — persistent structural sharing and allocation

- Status: PROPOSED
- Subsystem: C03/C05 persistent BTreeMap.
- Hypothesis: high fanout plus immutable dense storage keeps persistent update allocation proportional to tree height and retained memory substantially below full-copy alternatives.

## Workload

1. build a base map of N keys;
2. retain base;
3. create 10,000 successive updates with deterministic shuffled keys;
4. retain every 10th version;
5. repeat for insertion/replacement/removal mixes;
6. drop half of retained versions and force GC;
7. record retained memory again.

Sizes: 1k, 10k, optionally 100k.

## Required metrics

- new nodes/update;
- FrozenStorage allocations/update;
- entries/children copied/update;
- retained nodes/storage after version retention;
- GC time/cycles;
- RSS/heap bytes if supported;
- update ns/op.

## Correctness

Randomly sampled retained historical versions must still equal the independent model snapshot for their logical step.

## Candidate comparisons

- C03 persistent path-copy source implementation;
- C05 compact-node representation;
- optional small-map representation;
- host persistent-tree library only if semantics and memory accounting are clearly labeled incomparable.
