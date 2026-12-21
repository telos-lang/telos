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
- future PersistentVector nodes/tail;
- possible immutable BitSet words;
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

## Tier B — simple source structures validating reusable assistance

### BinaryHeap<T |= Ord>

Parser-valid source draft exists.

Purpose:

- isolate frozen-order activation cost;
- test List indexed-loop optimization;
- validate source heapify/sift performance without tree allocation complexity.

The source draft now includes O(n) bottom-up heapify and `pushPop` in addition to push/pop/replaceTop. Remaining work is measurement of frozen-order dispatch and optional sorted-drain utilities; no native heap policy is planned.

### Deque<T>

Parser-valid two-List source draft exists.

The two-stack implementation is the control baseline. Do **not** assume a native/circular-buffer substrate is needed.

Escalation sequence:

1. benchmark current two-List implementation;
2. land List temporary/splice optimizations;
3. remeasure;
4. only then evaluate generic circular dense storage.

### BitSet

Parser-valid List<Int>-word source draft exists with union/intersection/difference/xor plus subset/disjoint relations.

Remaining source work:

- ascending member iterator / next-set-bit helpers;
- optional immutable peer;
- bulk construction polish.

Only general Int operations such as popcount/trailing-zero count are candidates for lower-level assistance, and only if broadly useful.

### RingBuffer<T>

A parser-valid bounded circular sequence draft now exists over preinitialized `Buffer<Option<T>>`.

Purpose:

- streaming/scheduler FIFO workloads;
- O(1) endpoint operations with fixed capacity;
- validate bounded indexed storage and compiler proven-index lowering;
- provide the control implementation before any generic circular native storage.

### DisjointSet<T |= Hash>

A parser-valid union-find draft now exists over `MutMap<T, Int>` plus dense Lists using union-by-size and path compression.

Purpose:

- broadly useful graph/compiler utility;
- stress mutable hash lookup and tight indexed mutation;
- validate that source algorithms can become competitive through general collection optimization rather than native policy.

## Tier C — text construction and large persistent text

### StringBuilder improvements

Existing StringBuilder remains the one-shot `String` construction abstraction.

Priority problems:

- capacity constructor and reserve currently do no work;
- chunk accumulation creates one List entry per append;
- many tiny concatenations generate excessive intermediate chunks/strings.

Improve source/compiler/runtime mechanics without changing `toString -> String`.

### Rope

A concrete pure-Telos architectural source draft now exists under `source/universe/text/rope.telos`.

Role:

- persistent large UTF-8 text;
- cheap concatenation;
- persistent byte-range edits;
- subtree sharing;
- explicit O(n) flattening.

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

### PersistentDeque<T>

Do not design independently first.

Evaluate after PersistentVector/chunk storage is understood. Candidate approaches:

- pair of persistent vectors;
- finger tree;
- relaxed radix-balanced vector.

Choose from real workloads rather than catalog completeness.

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

### Radix / prefix trie

Study existing package-local trie use first, especially routing/compiler-prefix workloads.

Preferred future shape:

- compressed prefixes;
- adaptive child storage;
- explicit byte-vs-Unicode prefix semantics;
- static-evaluation/specialization for closed keyword tables.

No native trie policy.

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

See [standard-library-expansion.md](standard-library-expansion.md) for the dependency-ranked plan covering MultiMap/SetMultiMap, identity-keyed and finite-enum collections, PriorityQueue, IntervalSet, views, ordering/sequence algorithms, chunks/windows/scan/intersperse adapters, and explicit non-additions such as duplicate Queue/Stack storage classes.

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
