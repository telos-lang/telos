# Essential collection and text-structure roadmap

BTreeMap remains the forcing function for stable ordered evidence and reusable immutable storage. The wider roadmap now has a second purpose: improve existing Universe collections where the audit found accidental cost, and use new types only when they validate reusable mechanisms or fill a real semantic gap.

## Priority 0 — substrate and existing hot paths

### Stable bilateral ordering

C01 is shared infrastructure for every long-lived ordered topology:

- BTreeMap / BTreeSet;
- BinaryHeap;
- RangeMap;
- future IntervalTree;
- any sorted persistent sequence/index.

The reusable lower layer is frozen bilateral dispatch plus retained conformance evidence, not a BTree-only comparator.

### Runtime-sized immutable dense storage

C02 is shared by:

- persistent B-tree nodes;
- PersistentVector nodes and tail,
- immutable BitSet words,
- compact source-level indexes/builders.

The baseline remains copy-freeze from a bounded mutable builder.

### Existing List mutation hot path

Optimize the already-ratified `rawReplaceSlice` seam rather than adding native mutation verbs.

Primary experiments:

- scalarize nonescaping empty/one-element replacement Lists;
- specialize the existing splice implementation for empty/one replacement shapes;
- propagate known capacities into List builders;
- devirtualize concrete List iteration/indexed loops.

### IndexedDict / OrderedSet positional mutation

Eliminate the accidental full Vec clone + complete hash-position-index rebuild.

First candidate:

- in-place Vec operation;
- incremental `PositionIndex` repair;
- no new native selector;
- no re-running key hash/equality callbacks.

## Tier A — sorted B-tree family

### BTreeMap / MutBTreeMap

Primary implementation program. See `../architecture/btree-map.md` and `../architecture/implementation/`.

### BTreeSet / MutBTreeSet

Shares the exact map kernel and stable order capability.

Representation experiment after correctness:

- erase Unit value payload;
- preserve the same balancing/search implementation.

## Tier B — Source collections

The [API guide](api.md) lists the selected names and costs. The source pass
implements [endpoints](deque.md), [ring buffers](ring-buffer.md),
[packed sets](bitset.md), [partitions](disjoint-set.md),
[grouped keys](multi-map.md), [heaps](binary-heap.md) and
[stable priority queues](priority-queue.md). Validate source consumers and
artifacts independently. Priority families require retained order. Sharing
does not remove the cost of subsequent path-copy updates.

## Tier C — text construction and large persistent text

### StringBuilder improvements

Existing StringBuilder remains the one-shot `String` construction abstraction.

Priority problems:

- capacity constructor and reserve currently do no work;
- chunk accumulation creates one List entry per append;
- many tiny concatenations generate excessive intermediate chunks/strings.

Improve source/compiler/runtime mechanics without changing `toString -> String`.

### Rope

[Rope](rope.md) supports persistent byte edits and lazy chunks. A reusable
builder joins adjacent segments by binary carry. See the [source](../source/universe/text/rope.telos)
and [text consumer](../probes/rope/src/main.telos).

Rope is blocked from implementing today's `Text` trait because `Text.asSubstring -> Substring` assumes one contiguous String.

Required language/library migration:

```text
Text                 // streaming/general text
ContiguousText        // adds asSubstring
```

String and Substring implement both; Rope implements Text after cursor/line consumers are generalized.

## Tier D — persistent runtime-sized sequence

### PersistentVector<T>

Fills a real gap between mutable runtime-sized List and static-extent `Vector<T,N>`.

Working architecture:

- 32-way persistent trie;
- <=32 element tail;
- structural sharing;
- mutable correctness peer then optional exclusive transient nodes;
- C02 FrozenStorage/BoundedStorage substrate.

See `persistent-vector.md`.

### Deque and Queue

Use the two-Chain [Deque](deque.md) for persistent endpoints and the
two-List MutDeque for writable endpoints. Queue is a FIFO facade over those
peers. Consider a different private layout only after measuring splits,
branching histories and partial traversal.

## Tier E — specialized ordered indexes

### IntervalTree<K,V>

Targets overlapping intervals and stabbing/overlap queries.

Keep separate from `RangeMap`, whose contract is pairwise-disjoint normalized coverage.

Initial representation is an augmented balanced source tree with cached max-upper endpoint.

### RangeMap improvements

RangeMap already proves balanced persistent tree policy can live in Telos.

Improve rather than replace blindly:

- retained stable ordering evidence;
- recursive AVL invariant validator;
- perf attribution;
- only consider augmented/B-tree representation after measurements.

## Tier F — prefix/index structures

### String prefix maps

[StringPrefixMap](radix-trie.md) and its writable peer share a compressed
radix tree. A bitmap maps each next byte to its slot in a frozen dense
array. Compare storage and lookup costs for broad nodes, long shared keys
and closed keyword tables before considering specialization.

## Tier G — collection capability cleanup

### Indexed sequence traits

Potential source capabilities:

```text
IndexedSequence
MutableIndexedSequence
ContiguousSequence
```

These can unify generic algorithms over List/Array/Vector/Slice while allowing concrete final/native implementations to specialize.

Do not add a common inheritance superclass merely for code reuse.

### Exact-size iteration facts

Prefer compiler/private boundedness facts initially.

Only add a public `ExactSizeIterate`-style capability if it has useful semantic/API value beyond optimization.

## Tier H — measured native-snapshot cleanup

Bag/Bijection and some native persistent hash collections use callback-free snapshot Arrays for source iteration.

Keep that simple design until profiling demonstrates material allocation cost.

If needed, add one generic persistent-hash cursor substrate rather than collection-specific `rawNext` primitives.

## Wider standard-library expansion

[Standard library expansion](standard-library-expansion.md) separates the
selected families from candidates requiring identity keys, finite enum
domains or additional index contracts. Queue and Stack are public roles.
Each reuses its existing sequence storage.

## Priority rule

A new type or lower-level mechanism moves earlier only when at least one is true:

1. it fills a concrete missing semantic role used by Telos itself;
2. it validates reusable compiler/runtime assistance needed by multiple structures;
3. measurements identify an existing hot-path problem it directly addresses.

Do not build a collection catalog merely for completeness.

## Native-floor rule

TDR-0017/TDR-0018/TDR-0075 remain controlling architecture:

- storage/mechanical operations may live below the source layer when irreducible and ratified;
- public collection policy remains Telos source;
- performance is primarily recovered through representation, compiler lowering, specialization, and reusable mechanical seams;
- no per-verb native expansion merely because an operation is hot.
