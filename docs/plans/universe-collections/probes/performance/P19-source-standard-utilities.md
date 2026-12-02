# P19 — source standard collection utilities

- Status: PROPOSED
- Subsystem: pure Telos RingBuffer, DisjointSet, BinaryHeap/BitSet and future ordering/sequence algorithms.
- Hypothesis: general compiler/runtime mechanisms (proven indexes, Hash/Ord evidence specialization, cursor/product scalarization) can make standard collection policy competitive without native data-structure implementations.

## RingBuffer

Compare:

- source RingBuffer over Buffer<Option<T>>;
- two-List Deque for bounded FIFO workload;
- host VecDeque only as labeled ceiling.

Capacities:

```text
1, 8, 32, 256, 4096
```

Workloads:

- pushBack/popFront steady state;
- pushFront/popBack;
- alternating both ends;
- wrap at every capacity;
- full traversal.

Metrics:

- sends/op;
- bounds/normalization operations;
- Option/product allocation;
- ns/op;
- allocations;
- buffer slot writes.

Optimization ladder:

1. source baseline;
2. inlining/final projection;
3. proven-index;
4. Option scalar replacement;
5. generic circular storage only if still justified.

## DisjointSet

Sizes:

```text
10, 100, 10k, 100k
```

Patterns:

- chain unions;
- balanced unions;
- random union/find;
- repeated finds after compression;
- disconnected queries.

Metrics:

- MutMap lookups;
- hash/equality sends;
- List indexed reads/writes;
- parent edges traversed;
- compression writes;
- ns/op;
- allocations.

Optimization ladder:

1. source baseline;
2. allocation-free hash bucket probe;
3. cursor/call inlining;
4. proven List indexes;
5. retained Hash evidence specialization after R006.

## Ordering algorithms

When source sort/search drafts exist, compare:

- stable bottom-up merge sort;
- binary search/lower/upper bound;
- source with compiler mechanisms on/off;
- host sort/search as ceiling only.

Key types:

- Int;
- String;
- user Data with cheap Ord;
- user Ord with expensive/counted comparison.

## Decision

A native data-structure implementation is not justified merely because host containers are faster.

Escalate only when:

- source semantics are stable;
- general optimizer mechanisms have landed;
- the remaining cost is a reusable mechanical storage operation;
- the gap is material in realistic workloads.
