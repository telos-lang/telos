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
- PersistentVector<T> — confirmed core Universe type, runtime-sized persistent indexed sequence (source implemented);
- Deque / MutDeque, Queue / MutQueue and Stack / MutStack for endpoint operations.

### Keyed collections

- Map / MutMap — hash-keyed, insertion encounter order,
- MultiMap / MutMultiMap — ordered groups with duplicate values,
- Set / MutSet — hash-keyed sets;
- BTreeMap / MutBTreeMap — sorted map;
- BTreeSet / MutBTreeSet — sorted set;
- IndexedDict — mutable keyed + positional ordering;
- OrderedSet — mutable set + positional ordering;
- Bijection — persistent one-to-one map;
- Bag / MutableBag — multisets.

### Specialized indexes/text

- RangeMap;
- planned IntervalTree;
- [StringPrefixMap and MutStringPrefixMap](radix-trie.md),
- RingBuffer / MutRingBuffer,
- DisjointSet / MutDisjointSet,
- BitSet / MutBitSet,
- [Rope and RopeBuilder](rope.md),
- BinaryHeap / MutBinaryHeap and PriorityQueue / MutPriorityQueue.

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

## Selected additions

Use [the family table](api.md) for the implementation scope and
[roadmap](roadmap.md) for dependencies. Queue and Stack are public roles.
The writable FIFO delegates to MutDeque and the writable LIFO owns one
List. Persistent peers share immutable spines. Both bounded overwrite
directions are explicit. BinaryHeap and the stable PriorityQueue share
sift mechanics. BitSet uses existing Int operations. MultiMap keeps
duplicates in immutable groups. DisjointSet snapshots retain roots and sizes.

## Candidates requiring additional capabilities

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

### StringPrefixMap and MutStringPrefixMap

The [source index](radix-trie.md) uses compressed UTF-8 byte edges and
ordered dense children. The empty string is a valid key. A separate byte
index would need immutable key storage or a defensive copy.

## Tier C — algorithmic mutable structures

### DisjointSet and MutDisjointSet

The [partition contract](disjoint-set.md) defines the admission transaction,
root representation, lifetime and freeze semantics.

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

## Functional sequences

[Queue, Stack and Deque](deque.md) are persistent under their unprefixed
names. Avoid duplicate PersistentQueue, PersistentStack and PersistentDeque
spellings. PersistentVector keeps its prefix because Vector already denotes
an exact static extent.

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

### Separate queue and stack storage classes

The FIFO and LIFO roles reuse Deque, Chain and List. They do not require
independent native layouts.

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

Deque, MutDeque and Chain cover endpoint/persistent use cases with better locality.

Add only for a workload requiring stable interior node identity/splice semantics.

## Collection views

Map and MutMap have [repeatable views](utilities.md) for keys, values
and entries. The old one-shot selectors retain their return types.
Mutation checks belong to each active writable-map cursor. The view
itself continues to follow the owner.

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

[Ordering](utilities.md) defines stable sorting, bounds, binary search and
extrema. The wrappers acquire FrozenOrder once per operation. The separate
owner test drives the merge and search engine under a counted order. A
public run still requires C01. Selection by rank and specialized indexed
capabilities remain candidates for later work.

### Sequence algorithms and deduplication

[Sequence functions](utilities.md) handle prefix and suffix tests, mismatch,
common prefix length and reversed copies. List edits cover rotation, fill,
reversal and overlapping copies. Hash-based deduplication and frequencies
keep the first representative. Adjacent deduplication needs only ordinary
equality. Cross-list range exchange remains a separate operation.

## Iterator adapters

[The adapter guide](utilities.md) covers chunks, windows, scan, intersperse,
peekable and zipLongest. The longest-pair consumer has its own compiler
gate. The following potential sources need a boundedness contract.

### cycle

Only for repeatable Iterate, not arbitrary Iter.

Must reject/define empty and unbounded interactions carefully.

### repeat / repeatWith

Source constructors rather than adapters; naturally unbounded and must integrate with boundedness analysis.

## Map utilities

[Map filters, views and guarded updates](utilities.md) preserve the owner’s
key policy. The current source may hash a key again at commit. Native
fusion must preserve the observable callback and failure behavior.
Transforming a value to a new type and exporting keys as a Set require
an R006 conversion path that retains the original key evidence.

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

1. Qualify endpoint operations and bounded rings.
2. Test partition admission against colliding keys.
3. Test both heap facades under retained order.
4. Compare packed algebra against a Set model.
5. Check stable sort and search through the retained-order facade.
6. Qualify the adapter family across exhaustion, throws and artifact loading.

### Sequence 4 — substrate-dependent additions

1. Qualify PersistentVector and MultiMap storage readmission.
2. Measure branching persistent deque histories.
3. IntervalSet/IntervalTree integration;
4. Measure prefix map fan-out and long shared paths.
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
