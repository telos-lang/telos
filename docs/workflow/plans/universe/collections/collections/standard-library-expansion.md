# Standard Universe collection expansion

## Goal

Fill real semantic gaps in the Universe collection library while keeping the source-first architecture coherent.

This is not a catalog-completeness exercise. A new type belongs in Universe only when it provides a distinct semantic contract, validates reusable mechanisms, or is broadly useful enough that every package should not reinvent it.

## Existing families

Already present or actively planned:

### General sequences

- List<T> — mutable growable contiguous sequence;
- Array<T> — fixed runtime extent, element-mutable in ordinary runtime materialization and frozen when materialized from static evaluation;
- Vector<T,N> — immutable static-extent sequence;
- Slice<T> — read-only contiguous view;
- Buffer<T> — bounded mutable construction sequence;
- PersistentVector<T> — confirmed core Universe type, runtime-sized persistent indexed sequence (implementation planned);
- Deque<T> — planned dynamic double-ended sequence;
- PersistentDeque<T> — later persistent double-ended sequence.

### Keyed collections

- Map / MutMap — hash-keyed, insertion encounter order;
- Set / MutSet — hash-keyed sets;
- BTreeMap / MutBTreeMap — planned sorted map;
- BTreeSet / MutBTreeSet — planned sorted set;
- IndexedDict — mutable keyed + positional ordering;
- OrderedSet — mutable set + positional ordering;
- Bijection — persistent one-to-one map;
- Bag / MutableBag — multisets.

### Specialized indexes/text

- RangeMap;
- planned IntervalTree;
- planned radix/prefix trie;
- planned BitSet;
- planned Rope;
- planned BinaryHeap.

## Naming rules

Use semantic names, not representation names, unless representation is itself the contract.

Good:

- BTreeMap because sorted ordering and complexity family are meaningful;
- RingBuffer because bounded circular overwrite/queue semantics matter;
- IdentityMap because key relation differs;
- MultiMap because one key maps to several values.

Avoid:

- SmallMap / SmallVector as public semantic types;
- FastMap;
- CompactList;
- NativeQueue.

Those are implementation strategies.

## Tier A — complete the core general-purpose set

### RingBuffer<T>

Role:

- bounded FIFO/double-ended buffer;
- fixed logical capacity;
- O(1) push/pop at both ends;
- useful for streaming, schedulers, parsers, protocol framing, rolling histories.

Initial source representation:

```text
RingBuffer<T>
  storage: Buffer<Option<T>>  // prefilled to capacity
  head: Int
  count: Int
  mutationVersion: Int
```

No native circular-buffer object initially.

Operations:

```text
capacity
size
isEmpty
isFull
first
last
pushBack(value) -> Result<Unit, Error>
pushFront(value) -> Result<Unit, Error>
popFront -> Option<T>
popBack -> Option<T>
clear
iter
```

Optional explicit overwrite operations:

```text
pushBackOverwriting(value) -> Option<T>
pushFrontOverwriting(value) -> Option<T>
```

Do not make ordinary push silently overwrite.

Iteration should be fail-fast because the new type owns its semantics and structural mutation changes logical order.

Escalate to generic circular native storage only after source/Buffer measurement. See [RingBuffer contract](ring-buffer.md) for invariants, no-op and iterator behavior.

### BinaryHeap<T |= Ord>

Already drafted.

Complete standard surface:

- O(n) from/heapify;
- push;
- pop;
- peek;
- replaceTop;
- pushPop;
- clear.

Potential additions:

- drainSorted iterator;
- intoSortedList;
- min-heap mode only through a reverse-order wrapper/evidence, not duplicated implementation.

### PriorityQueue<T,P |= Ord>

Distinct from BinaryHeap when payload and priority are separate.

Conceptual:

```text
data PriorityItem<T,P>(value:T, priority:P, serial:Int)

PriorityQueue<T,P |= Ord>
  heap: BinaryHeap<PriorityItem<T,P>>
```

Tie policy must be explicit.

Recommended default: stable FIFO among equal priorities using monotonic serial.

That gives scheduler-friendly semantics rather than exposing BinaryHeap's unspecified equal-element order.

Source implementation should reuse a comparison-parameterized private heap kernel. See [PriorityQueue contract](priority-queue.md) for retained priority evidence and the shared failure-atomic heap blocker.

### BitSet

Already drafted with algebra.

Complete surface:

- member iterator in ascending bit order;
- first/last set bit;
- nextSetBit(after:);
- union/intersection/difference/xor;
- subset/disjoint;
- mutable and optional persistent peer;
- bulk from iterable of nonnegative Int.

Do not add popcount/ctz primitives until measured as general Int operations.

## Tier B — keyed semantic families

### MultiMap<K |= Hash,V>

Role:

one key class maps to multiple values.

Do not define value multiplicity ambiguously.

Recommended primary family:

```text
MultiMap<K,V>
  key order: first key admission
  values per key: insertion order
  duplicates: preserved
```

Persistent representation after PersistentVector exists:

```text
Map<K, PersistentVector<V>>
```

Mutable peer:

```text
MutMultiMap<K,V>
  MutMap<K, List<V>>
```

Core operations:

```text
sizeKeys
sizeValues
get(key) -> Iterate/View<V>
adding(value, for:key)
removing(value, for:key)       // Eq semantics must be explicit
removingAll(for:key)
containsKey
contains(key,value)
entries                        // repeated (key,value) pairs
groups                         // (key, values-view)
```

A set-valued multimap is a separate semantic policy:

```text
SetMultiMap<K,V |= Hash>
```

Do not hide duplicate-elimination policy behind one configurable type.

### IdentityMap<K,V> / IdentitySet<K>

Role:

key relation is exact object identity, independent of user Hash/Eq behavior.

Candidate bound:

```text
where K <: Object
```

Key hash would use a final Object identityHash; equivalence uses ===. The current Object source does not expose identityHash. See [feasibility audit](../analysis/identity-and-enum-collections.md); do not substitute ordinary hash.

Benefits:

- graph traversal visited maps;
- memoization keyed by object identity;
- object registries;
- avoids arbitrary user callbacks.

Prefer a source wrapper over a reusable internal identity-key substrate if practical.

Do not reinterpret ordinary Map as identity-based for Object keys.

### EnumSet<E> / EnumMap<E,V>

High-value finite-domain specialization, but blocked on a canonical stable enum-case index contract.

Potential representation:

```text
EnumSet<E>     bitset over case ordinal
EnumMap<E,V>   dense optional-value array over case ordinal
```

Semantic prerequisites:

- exact enum type;
- stable case identity;
- canonical dense ordinal or compiler-generated case-index table;
- behavior-independent indexing.

Do not use reflection display order as an accidental index. Enum alone is not a finite dense domain; see [feasibility audit](../analysis/identity-and-enum-collections.md).

Benefits:

- O(1) no-hash-callback lookup;
- compact static tables;
- strong static-evaluation opportunities.

### IntervalSet<K |= Ord>

A value-only interval coverage structure.

Potentially layer over RangeMap<K,Unit> if RangeMap normalization exactly matches desired set semantics.

Do not create a second interval normalization algorithm unless the API differs materially.

### PrefixMap / RadixMap

The planned compressed radix trie should surface map/set semantics cleanly.

Need separate key domains:

- BytesPrefixMap<V>;
- StringPrefixMap<V> with Unicode/UTF-8 semantics explicitly chosen.

Avoid one Dynamic prefix structure.

## Tier C — algorithmic mutable structures

### DisjointSet<T |= Hash>

Mutable union-find.

Role:

- connectivity/components;
- compiler graph analyses;
- clustering;
- Kruskal-style algorithms;
- equivalence-class maintenance.

Source representation:

```text
index: MutMap<T,Int>
values: List<T>
parent: List<Int>
rankOrSize: List<Int>
```

Operations:

```text
add(value) -> Bool
contains(value)
representative(value) -> Option<T>
union(a,b) -> Option<Bool>
connected(a,b) -> Option<Bool>
componentSize(value) -> Option<Int>
componentCount
size
```

Use path compression + union-by-size/rank in Telos source.

Hash evidence lifetime follows Map. See [DisjointSet contract](disjoint-set.md) for representative semantics and the required failure-atomic admission mechanism.

### SlotMap / GenerationalArena

Useful for compilers/servers when stable logical handles are needed across removals.

Not immediate Universe Tier A.

Prerequisites:

- clear handle-generation semantics;
- stale-handle detection;
- integer overflow policy;
- likely Data handle type.

Potential:

```text
data SlotKey(index:Int, generation:Int)
SlotMap<T>
```

Source can use Lists/free-list first.

Promote only if multiple core packages need it.

### SparseSet

Integer-domain O(1) add/remove/contains plus dense iteration.

Useful for ECS/compiler sets.

Representation:

```text
dense: List<Int>
sparse: List<Int>
```

Different from BitSet:

- sparse large integer domains;
- O(number of members) iteration/memory around max index still needs sparse growth policy.

Likely package utility before Universe unless demonstrated broadly useful.

## Tier D — persistent functional structures

### PersistentDeque<T>

Defer representation decision until PersistentVector benchmarks exist.

Candidates:

- pair of PersistentVector;
- finger tree;
- relaxed radix-balanced vector.

Required contract:

- O(1) or amortized/sublog endpoint operations;
- persistent sharing;
- efficient iteration;
- split/concat if representation supports it.

### PersistentQueue<T>

Do not add as independent storage if PersistentDeque exists.

Possible thin semantic wrapper/view with only FIFO operations if API clarity proves valuable.

### PersistentStack<T>

Likewise, a functional Chain/list already covers stack semantics.

Avoid duplicate core storage.

## Tier E — cache/filter utilities, not foundational collections

### LruCache<K,V>

There is already LRU functionality in the weave package.

Do not duplicate into Universe until a general cross-package need and semantics are clear.

Potential future Universe type should be mutable, bounded, and explicit about callback/reentrancy behavior.

### BloomFilter<T |= Hash>

Probabilistic structure, not a general collection.

Keep in a specialized package unless foundational workloads demand it.

### CountMinSketch / HyperLogLog

Specialized algorithms; not Universe core.

## Explicit non-additions

### Queue<T> and Stack<T> storage classes

Do not add separate storage merely for names.

Deque/List/functional Chain already supply those mechanics.

If API-role wrappers are desired, they should be zero/low-cost source abstractions.

### OrderedMap

Avoid name ambiguity.

Telos already uses "ordered" for positional/reorderable structures.

Sorted maps are BTreeMap.

Insertion-order hash maps are Map/MutMap by existing contract.

### SmallVector / SmallMap

Implementation optimization, not semantic family.

Compiler/runtime may introduce inline small representation transparently.

### LinkedList

No clear semantic gap.

Deque/PersistentDeque/Chain cover endpoint/persistent use cases with better locality.

Add only for a workload requiring stable interior node identity/splice semantics.

## Collection views

Views should be preferred over materialization where the value has a stable backing lifetime.

Candidates:

### KeysView / ValuesView / EntriesView

Current Map keys/values are one-shot iterators.

A repeatable view may provide:

```text
size
iter
contains where meaningful
```

Do not silently change existing selector return types without compatibility review.

Potential new names:

- keyView;
- valueView;
- entryView.

### ReversedView<S>

For indexed repeatable sequences, lazy reverse traversal without copying.

Requires IndexedSequence + stable size/index semantics.

### ChunksView / WindowsView

For contiguous/indexed sequences:

- chunks(of:n);
- windows(of:n).

Use Slice views when source lifetime/alias semantics permit.

For arbitrary Iterate, use lazy buffering adapters instead.

## Algorithm modules

Do not attach every algorithm to every concrete type.

Create capability-oriented source modules.

### Ordering algorithms

Requires stable comparison evidence for one operation:

```text
sorted(source)
sort(list)
stableSort(list)
binarySearch
lowerBound
upperBound
equalRange
partitionPoint
min
max
minMax
select/nthElement
```

Prefer traits/capabilities:

```text
IndexedSequence
MutableIndexedSequence
ContiguousSequence
```

Sort implementation begins in Telos source.

Potential algorithms:

- stable bottom-up merge sort as correctness baseline;
- introsort/PDQ-style unstable sort later if required;
- insertion sort cutoff for small spans;
- compiler inlining/proven-index elimination.

Do not move sorting policy into Rust wholesale.

### Sequence algorithms

Generic:

- reversed copy;
- reverseInPlace for mutable indexed sequence;
- rotate;
- fill;
- copy;
- copyWithin;
- swapRanges;
- startsWith / endsWith;
- lexicographicCompare under comparator/evidence;
- mismatch / commonPrefixLength.

### Deduplication

Distinct policies must be named:

- deduplicated() via Hash — global uniqueness;
- deduplicatedAdjacent() via Eq — consecutive only;
- sortedUnique() when sorted relation is known.

Do not make "unique" ambiguous about order/equality relation.

## Iterator adapter expansion

Existing lazy adapters are already broad.

High-value missing adapters:

### chunks(n)

For generic Iterate, yields List<Item> chunks.

For contiguous indexed sources, a separate view can yield Slice.

### windows(n)

Generic version needs rolling buffer.

Contiguous version can yield Slice views.

### scan(initial,using)

Stateful lazy fold yielding intermediate states.

### intersperse(separator)

Useful for rendering and sequence construction.

### zipLongest

Distinct from existing strict zip.

Result item should encode missing lane explicitly, likely Options or a sum data shape.

### peekable

Cursor wrapper with one-item cache.

### cycle

Only for repeatable Iterate, not arbitrary Iter.

Must reject/define empty and unbounded interactions carefully.

### repeat / repeatWith

Source constructors rather than adapters; naturally unbounded and must integrate with boundedness analysis.

## Map utilities

Source-level transforms:

```text
mapValues
compactMapValues
filterEntries
filterKeys
filterValues
keysSet
valuesList
inverted/grouped variants where lawful
```

Prefer generic Iterate + Collect implementations when they do not need Map-specific key semantics.

### Entry/update API

An ergonomic mutable entry API is attractive but has semantic complexity because Telos does not have Rust-like lexical mutable borrows.

Avoid exposing storage-slot handles.

Safer operations:

```text
update(key, with:)
update(key, default:, with:)
getOrInsert(key, default:)
remove(key, if:)
```

Need exact callback/reentrancy and hash-call-count semantics before native fusion.

Source implementations are acceptable first even if they hash twice.

## Capacity utilities

Physical capacity is not collection identity.

Developer-facing hints can still be useful:

- List.reserve;
- MutMap.reserve;
- MutSet.reserve;
- RingBuffer fixed capacity;
- builder exact/upper-bound capacity.

Rules:

- reserve cannot change logical contents;
- failure semantics explicit;
- compiler may ignore/elide redundant reserve where non-observable;
- no capacity enters equality/hash.

Private compiler cardinality propagation remains preferred for generic Collect.

## Static evaluation opportunities

Closed static values should allow compile-time construction of:

- EnumSet/EnumMap;
- BitSet constants;
- BTreeMap/BTreeSet;
- radix keyword tables;
- sorted lookup tables;
- PersistentVector;
- interval tables.

Use the same collection semantics/algorithms rather than separate "constexpr collection" implementations.

## Recommended implementation sequence

### Sequence 1 — finish shared foundations

1. stable Hash/KeyEq evidence audit and closure;
2. C01 stable Ord evidence;
3. C02 dense storage;
4. collection optimizer/cardinality/proven-index infrastructure.

### Sequence 2 — mature current families

1. List source/runtime fast paths;
2. Map/Set allocation/tombstone/order-cursor improvements;
3. IndexedDict/OrderedSet position-index repair;
4. StringBuilder/rawJoin;
5. RangeMap stable evidence/validation.

### Sequence 3 — low-risk standard additions

1. RingBuffer source baseline;
2. DisjointSet source implementation;
3. PriorityQueue on BinaryHeap;
4. BitSet iterator/algebra completion;
5. ordering/sequence algorithm modules;
6. chunks/windows/scan/intersperse adapters.

### Sequence 4 — substrate-dependent additions

1. MultiMap on PersistentVector/Map;
2. PersistentDeque;
3. IntervalSet/IntervalTree integration;
4. radix/prefix maps;
5. EnumSet/EnumMap after stable ordinal contract.

### Sequence 5 — measured specialized additions

IdentityMap/IdentitySet can move earlier if graph/compiler workloads show repeated identity-key wrappers are material.

SlotMap/SparseSet move into Universe only after repeated package-local demand.

## Acceptance rule for every new family

A new standard collection must specify:

- equality/key relation;
- mutability and identity;
- iteration order;
- mutation-during-iteration rule;
- representative policy;
- persistence/sharing semantics;
- complexity targets;
- failure/resource semantics;
- callback order/reentrancy;
- Hash/Ord evidence lifetime;
- conversion behavior;
- compiler/runtime assistance boundary.

No type is "standard" merely because another language ships one.
