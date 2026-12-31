# Verification matrix

These tables define obligations. [Status](../STATUS.md) records results.
The [consumer](../probes/contracts/src/main.telos) uses the same public imports
as an application. Run the [ordered program](../probes/ordered/src/main.telos)
separately once retained comparison evidence is available.

| Families | Focused examples | Additional promotion evidence |
| --- | --- | --- |
| Queue and Stack | FIFO, LIFO, one-shot collection, saved versions and nested None | Aliases, cursor retention, payload release and long alternating workloads |
| Deque | Split in either direction, repeated drains, 512 deterministic model steps | Exhaustive short histories, repeated forks and mutation during callbacks |
| RingBuffer | Zero capacity, rejection, overwrite in both directions, nested None | Slot release under GC and repeated wrap around non-power-of-two capacities |
| BitSet | Word boundary, empty high words, cached size, mixed algebra | Random differential Set model, sparse indices and storage limits |
| PersistentVector | Empty and full chunks, tail promotion, replace and root collapse | Structural model, exact applied type, GC and integer limits |
| MultiMap, Map, Set | Labeled pairs from one-shot cursors, duplicates, key order, thaw | Stateful and throwing key evidence, reentry and collisions |
| Map views and updates | Independent cursors, snapshot vs live size, throws and reentry | Stateful key callbacks and version changes on every update path |
| Iter adapters | Partial batches across errors, pull counts, full windows, nested peek, failed scan, separators and invalid widths | Typed optional lanes in the separate longest probe and reentrant upstream pulls |
| Algorithms | Hash and adjacent reductions, empty patterns, mismatch, reversal, rotations and overlapping spans | Exhaustive small spans, one-shot throws and comparison-transcript tests |
| Ordered algorithms | Counted stable merge, linear bounds oracle, ties, extrema, failed comparisons and conflicting edits | Capture one real Ord world per invocation and prove behavior after publication |
| StringPrefixMap | 256 deterministic edits against a hash map, UTF-8 splits, mid-edge prefix, saved cursor | Wide fans, deep terminal chains, storage identity and retained keys under GC |
| Rope | Partial leaves, malformed byte ranges, persistent edits, repeated snapshots and AVL validator | Long randomized edits and retention of large partial leaves |
| DisjointSet | Duplicate admission, missing members, union and frozen connectivity | Forest invariants, component label model, reentry and failed admission |
| BinaryHeap, PriorityQueue | Max ordering, bulk heapify, replacement and FIFO ties across thaw | Throw at each comparison depth and check old slots and serial, test publication and GC |

## Ordered maps, ordered sets and storage

| Dimension | Persistent Map | Mutable Map | Set peers | Storage substrate |
| --- | ---: | ---: | ---: | ---: |
| empty/singleton | ✓ | ✓ | ✓ | ✓ |
| insert new | ✓ | ✓ | ✓ | ✓ |
| replace Equal | ✓ | ✓ | n/a | n/a |
| representative preservation | ✓ | ✓ | ✓ | n/a |
| root split | ✓ | ✓ | ✓ | n/a |
| deep split | ✓ | ✓ | ✓ | n/a |
| leaf delete | ✓ | ✓ | ✓ | ✓ |
| borrow left/right | ✓ | ✓ | ✓ | n/a |
| merge | ✓ | ✓ | ✓ | n/a |
| root collapse | ✓ | ✓ | ✓ | n/a |
| lookup hit/miss | ✓ | ✓ | ✓ | n/a |
| lower/upper bound | ✓ | ✓ | ✓ | n/a |
| sorted iteration | ✓ | ✓ | ✓ | iteration only |
| range iteration | ✓ | ✓ | ✓ | n/a |
| old versions unchanged | ✓ | n/a | ✓ | frozen only |
| fail-fast mutation | n/a | ✓ | mutable set | builder if exposed |
| exhausted iterator | n/a | ✓ | ✓ | if applicable |
| freeze/thaw alias safety | ✓ | ✓ | ✓ | ✓ |
| GC through payload | ✓ | ✓ | ✓ | ✓ |
| resource limit | ✓ | ✓ | ✓ | ✓ |
| DispatchWorld publication | ✓ | ✓ | ✓ | n/a |
| artifact round trip | ✓ | ✓ | ✓ | if serialized |
| static evaluation | if supported | n/a | if supported | if supported |
| optimizer off/on equivalence | ✓ | ✓ | ✓ | ✓ |
| property operation sequences | ✓ | ✓ | ✓ | focused |
| exhaustive small state | ✓ | ✓ | ✓ | ✓ |

## Test ownership

Move accepted public behavior into Universe package tests at promotion.
Keep internal invariants in tests with access to the owning module.
Use semantic tests for evidence, core tests for storage and GC, compiler
tests for lowering, and the performance suite for measurements. The
programs here exercise an isolated overlay. They cannot certify the
installed Universe.
