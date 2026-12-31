# Performance verification

All accepted measurements follow `docs/perf/METHODOLOGY.md`.

## Collection measurements

Use the [public consumer](../probes/contracts/src/main.telos) for correctness.
Keep startup, analysis, compilation, artifact loading, input generation and
validation outside an operation timer. Require the same answer and callback
order from the reference and candidate before comparing their costs. Report
cold and warmed runs separately. A Telos release contract mode alone says
nothing about the host compiler profile.

| Operation | Reference | Measure separately |
| --- | --- | --- |
| Queue fill and drain | FIFO order from List with a read index | Ordinary dequeue, split latency, moves per item and retained capacity |
| Stack push and pop | List tail operations | Endpoint cost, top-first collection, snapshot creation and retained tails |
| Deque alternating ends | Contiguous List model | One long lineage, repeated forks at the same split, prefix and full traversal |
| Ring overwrite | Fixed-capacity sequence model | Fill, reject and evict, slot clears and retained references after removal |
| Vector collection | Repeated persistent append | 31/32/33, 1055/1056/1057 and larger boundaries, slots copied, allocations and retained versions |
| Bit operations | Set of the same members | Density, highest bit, empty word runs, cardinality queries and algebra |
| Grouped entries | Map of immutable per-key sequences | Duplicate rate, skew, callback count, group removal and cursor allocations |
| Disjoint sets | Label-per-member partition | Random unions, repeated finds after compression, failed admission and snapshots |
| Heap operations | Repeated insertion and a sorted-list model | Heapify, comparisons, slot moves, equal priorities and failed comparisons |

A compiler optimization must preserve mutation checks, errors, callback
count and order. Compare the guarded and fallback paths under method
publication. See [assistance candidates](../architecture/implementation/performance-assistance-matrix.md).

## Questions to answer

Performance testing is not one leaderboard. Each experiment must answer a specific question.

### P1 — algorithmic shape

- How do degree and search policy affect comparisons, height, splits, and bytes?

### P2 — source abstraction cost

- How many VM instructions/dispatches does one lookup/update execute?
- Which Telos calls dominate?

### P3 — storage representation

- Does contiguous sealed storage reduce allocation/cache/GC cost relative to source-object nodes?

### P4 — comparison dispatch

- What fraction of time is spent obtaining/activating `Ord` behavior?
- Does stable evidence specialization materially reduce it?

### P5 — persistent allocation

- nodes/storage blocks allocated per update;
- retained bytes across version chains;
- freeze/build costs.

### P6 — iteration

- full scan throughput;
- range scan startup and per-entry cost;
- iterator allocation/state cost.

## Workload matrix

Use deterministic fixed seeds and record them.

| Axis | Values |
| --- | --- |
| size | 0, 1, 4, 8, 16, 64, 1k, 10k, optionally 100k |
| input order | ascending, descending, shuffled fixed seed |
| key type | Int; String; user data key with Ord |
| operation | lookup hit, lookup miss, set new, replace, remove, iterate, lowerBound, range |
| map kind | persistent, mutable |
| build mode | repeated insert, mutable+freeze, sorted bulk |
| state | cold process and defined warm mode where meaningful |

## Comparison baselines

### Telos hash Map

Useful for developer choice and broad runtime overhead.

Do not claim BTreeMap should beat hash Map on point lookup; sorted/range semantics differ.

### Source/reference BTreeMap

The primary baseline for each optimization.

### Native host BTreeMap

Useful as a ceiling/reference for structural algorithm performance.

It is not a fair semantic substitute when Telos dispatch/evidence behavior is richer. Report the gap; do not hide it.

## Metrics

Collect when supported:

- ns/op or operations/s with stated statistic;
- comparisons/op;
- VM opcodes/op;
- dispatches/op;
- inline-cache hit/miss;
- node splits/merges;
- allocations/op;
- allocated bytes/op;
- retained bytes for persistent version chains;
- peak RSS only if actually measured;
- GC cycles/time;
- artifact/code size if compiler specialization expands code.

## Fanout experiment

Test at least max-key capacities around 7/15/31/63.

Interpretation:

- lower fanout: greater height, less in-node work;
- higher fanout: lower height, more comparisons/copy bytes;
- optimal fanout may differ by key/comparison cost.

Do not choose from the Python structural model alone.

## Search-policy experiment

For each degree:

- linear;
- binary;
- hybrid threshold.

Use identical tree shape and data where possible. Report comparison counts separately from wall time.

## Persistent-version benchmark

Important workload often missed:

1. build base map;
2. retain it;
3. create N successive maps with random updates;
4. retain selected versions;
5. report time and retained memory.

This measures structural sharing rather than only ephemeral update speed.

## Range benchmark

Cases:

- empty result;
- one result;
- 1%;
- 10%;
- full map.

Measure lower-bound startup separately where possible.

## Acceptance of an optimization

An optimization may merge when:

- correctness gates pass;
- effect is repeatable under the protocol;
- gain is material for the targeted workload or unlocks broader infrastructure;
- regressions are understood;
- code/maintenance complexity is justified;
- it does not consume semantic flexibility accidentally.

Negative/inconclusive results are retained as evidence.

## Centralization

Experiment-specific raw files may begin here. Once a configuration becomes accepted performance state, copy/migrate the run according to `docs/perf` conventions and link back rather than creating a second performance authority.
