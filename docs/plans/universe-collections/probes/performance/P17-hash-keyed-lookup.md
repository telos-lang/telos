# P17 — hash-keyed lookup allocation and collision cost

- Status: PROPOSED
- Subsystem: MutMap/MutSet/MutableBag/IndexedDict/OrderedSet shared ordered-hash lookup + persistent HAMT collision lookup.
- Hypothesis: callback-safety snapshots currently introduce avoidable host Vec allocation; copying one slot/pair at a time removes allocation without changing Hash/KeyEq callback order or reentrancy semantics.
- Baseline: production `bucket(...).to_vec()` and collision `entries.to_vec()` callback probes.
- Candidate: planning `ordered_hash.rs` / `persistent_hash.rs` one-candidate-at-a-time probes.

## Workloads

Sizes:

```text
1, 8, 64, 1k, 10k, 100k
```

Collision distributions:

- ordinary well-distributed Int/String keys;
- forced 2-way collision;
- forced 8-way collision;
- forced 64-way collision;
- all keys one bucket (adversarial correctness/perf ceiling);
- numeric SameValueZero NaN/signed-zero lanes.

Operations:

- hit first candidate;
- hit middle candidate;
- hit final candidate;
- miss in occupied bucket;
- miss in absent bucket;
- insert replacement;
- insert new collision member;
- removal.

Run for persistent and mutable keyed families where applicable.

## Metrics

- host allocations/op;
- host allocated bytes/op;
- hash sends/op;
- key-equivalence sends/op;
- copied candidate slots/pairs;
- ns/op;
- GC collections/pressure;
- reentrant-lock enter/exit count.

## Correctness controls

- user hash throws;
- user equality throws at candidate N;
- equality performs read-only reentrant lookup on same collection;
- equality attempts structural mutation and receives the canonical rejection;
- numeric keys never route through replaceable public equality;
- collision candidate order/callback count unchanged between baseline/candidate.

## Decision

Land the allocation-free probe if:

- allocation count becomes zero for ordinary lookup/collision scans;
- callback trace is identical;
- no meaningful regression appears for one-element buckets;
- reentrant mutation safety remains unchanged.

This probe does **not** authorize Hash/KeyEq devirtualization; R006 remains separate.
