# Choosing a collection

Import new families from `universe.collection`. The [status record](../STATUS.md)
distinguishes the source overlay from the installed library. No new name
changes the meaning of a literal or enters the implicit prelude.

## Choose by operation

| Need | Persistent or frozen | Writable | What determines order |
| --- | --- | --- | --- |
| Process requests in arrival order | `Queue<T>` | `MutQueue<T>` | Oldest first |
| Undo the most recent action | `Stack<T>` | `MutStack<T>` | Top first |
| Add or remove at either end | `Deque<T>` | `MutDeque<T>` | Front to back |
| Bound a sliding history | `RingBuffer<T>` | `MutRingBuffer<T>` | Front to back, independent of wrap |
| Edit a runtime-sized sequence and retain versions | `PersistentVector<T>` | `MutPersistentVector<T>` | Index |
| Look up one value per hash key | `Map<K,V>` | `MutMap<K,V>` | First key admission |
| Match or enumerate string prefixes | [`StringPrefixMap<V>`](radix-trie.md) | `MutStringPrefixMap<V>` | Ascending UTF-8 bytes, prefix before extensions |
| Assemble and edit UTF-8 text | [`Rope`](rope.md) | `RopeBuilder` | Left to right, in `universe.text` |
| Keep duplicates per key | `MultiMap<K,V>` | `MutMultiMap<K,V>` | First key admission, then group insertion |
| Keep one member per hash class | `Set<T>` | `MutSet<T>` | First admission |
| Scan keys in an interval | `BTreeMap<K,V>` | `MutBTreeMap<K,V>` | Retained `Ord` on keys |
| Seek a lower or upper bound | `BTreeSet<T>` | `MutBTreeSet<T>` | Retained `Ord` on members |
| Track dense nonnegative integers | `BitSet` | `MutBitSet` | Increasing integer |
| Track connectivity | `DisjointSet<T>` | `MutDisjointSet<T>` | Representatives can change on union |
| Repeatedly extract the greatest item | `BinaryHeap<T>` | `MutBinaryHeap<T>` | Greatest first, ties unspecified |
| Schedule payloads by separate priority | `PriorityQueue<T,P>` | `MutPriorityQueue<T,P>` | Greatest priority first, FIFO for ties |
| Count occurrences | `Bag<T>` | `MutableBag<T>` | Existing occurrence contract |

Use `List<T>` for ordinary mutable append and indexed access, `Array<T>` for
runtime fixed length, and `Vector<T,N>` when length belongs to the type.
A `Slice<T>` can observe backing writes. A `Buffer<T>` grows an initialized
prefix up to its bound. `Bytes` owns mutable octets. These contracts and
the existing literal rules stay in force. `Chain<T>` remains available for
explicit shared tails.

Use `IndexedDict` or `OrderedSet` when callers rearrange positions, `Bijection`
for a one-to-one association, and `RangeMap` for disjoint interval coverage.
`Range`, `Bound`, `Interval` and entry products keep their existing roles.
The [family index](../../../../../spec/universe/collection/collection-families.md)
links the individual contracts.

For [map views, callback updates, iterator adapters and algorithms](utilities.md),
choose between a live view, an independent result and an in-place List edit.
Use [StringPrefixMap](radix-trie.md) to match overlapping keys and
[Rope](rope.md) to edit UTF-8 text without flattening every intermediate result.

## FIFO and LIFO

```telos
from universe.collection import Queue, MutStack

let waiting = Queue<String>().enqueuing("parse").enqueuing("typecheck")
let step = waiting.dequeuing.unwrap
let task = step.value
let remaining = step.rest
let undo = MutStack<String>()
undo.push(task)
let checkpoint = undo.freeze
let latest = undo.pop
```

Here `task` is `"parse"`. The original queue still has both items. The stack
is empty after the pop and `checkpoint.peek` still contains `"parse"`.
Unwrap is safe here because the example constructs nonempty inputs. For
unknown input, use `while let Option::Some(item) = work.dequeue` or match
the result. A stored `None` yields `Some(None)`.

| Operation | Queue | Stack | Deque |
| --- | --- | --- | --- |
| Observe | `peek` | `peek` | `first`, `last` |
| Persistent addition | `enqueuing(x)` | `pushing(x)` | `pushingFront(x)`, `pushingBack(x)` |
| Persistent removal | `dequeuing` | `popping` | `poppingFront`, `poppingBack` |
| In-place addition | `enqueue(x)` | `push(x)` | `pushFront(x)`, `pushBack(x)` |
| In-place removal | `dequeue` | `pop` | `popFront`, `popBack` |

Each persistent removal returns `Option<(value: T, rest: Family<T>)>`.
Writable removal returns `Option<T>`. All six types have `size`, `isEmpty`,
`iter`, and `collect`. Writable peers also have `clear`. Collection consumes a
source once, in traversal order. Collecting 1, 2, 3 as a stack puts 1 on top.
Pushing those three values in succession puts 3 on top.

## Bounded histories

```telos
from universe.collection import MutRingBuffer

let history = MutRingBuffer<Int>(2)
history.pushBack(4).unwrap
history.pushBack(5).unwrap
let full = history.pushBack(6)
let evicted = history.pushBackOverwriting(6).unwrap
let saved = history.freeze
```

The first attempt to add 6 returns an error. The explicit overwrite
returns `Some(4)`. The snapshot contains 5 and 6. [Ring buffers](ring-buffer.md)
specify zero capacity, cursor lifetime and the two overwrite directions.

## Grouped values

```telos
from universe.collection import MutMultiMap

let tags = MutMultiMap<String, Int>()
tags.add(3, for: "red")
tags.add(9, for: "blue")
tags.add(3, for: "red")
let old = tags.freeze
tags.remove(3, for: "red")
```

`old.size` is 3 and `old.keyCount` is 2. Its iterator yields red 3, red 3,
blue 9. `tags.values(for: "red")` contains one 3. `get` distinguishes a
missing key from a present group. [MultiMap](multi-map.md) describes
removal costs and the snapshot guarantee.

## Persistent sequences and membership

```telos
from universe.collection import PersistentVector, MutBitSet, MutDisjointSet

let v = PersistentVector<String>().appending("first").appending("last")
let edited = v.setting("next", at: 1)
let visited = MutBitSet()
visited.insert(63)
visited.insert(130)
let after = visited.nextSetBit(after: 63)
let graph = MutDisjointSet<String>()
graph.add("parser")
graph.add("lexer")
let joined = graph.union("parser", "lexer")
```

Here `v.last` still contains "last" and `edited.last` contains "next".
The next set bit is 130. The first union returns Some(true). The same
union returns Some(false) on repetition. A missing member gives None.

For a new keyed value use `map.setting(v, for: k)` or `set.adding(x)`.
The writable peers use `insert(v, for: k)` or `insert(x)`. Map collection
retains the first key position and last mapped value. MultiMap collection
retains all values. `thaw` and `freeze` preserve the representatives.

## Ordered operations

Use [ordered algorithms](utilities.md) for a stable sorted copy, in-place
sort, binary search, bounds and one-pass extrema. A binary search returns
the first equal index or the insertion position. The public overloads
capture a single order for the duration of the call.

A [sorted map](btree-map.md) stores one value per class under its captured
order. Use `lowerBound(k)` for the first key at least k, `upperBound(k)`
for the first strictly greater key, and `entries(in: span)` for a range.
[Sorted sets](btree-set.md) use `values(in: span)`. Choose
[BinaryHeap](binary-heap.md) to pop the largest value or
[PriorityQueue](priority-queue.md) to dequeue the oldest payload at the
greatest priority. Their separate execution gate requires retained order.

## Ownership and cost

`freeze` leaves every alias to a writable object usable. `thaw` always
returns a distinct writable owner. Payload references remain shared. A
frozen ring, heap, priority queue or partition is a snapshot. Use `thaw`
for a batch of edits and freeze once. Queue, stack, deque, vector,
bitset and keyed values also have persistent updates.

| Family | Freeze / thaw | Important cost |
| --- | --- | --- |
| Stack | O(n) / O(n) | Persistent push and pop O(1). Writable push amortized O(1) |
| Queue, deque | O(n) / O(n) | Amortized O(1) endpoints along a history. Branches can repeat an O(n) split |
| Ring | O(size) / O(capacity) | Writable endpoint edits and logical reads O(1) |
| Vector, B-trees, grouped map, prefix map | O(1) / O(1) | Writable peers publish a persistent root. Edits still copy affected paths |
| Packed set | O(words) / O(words) | Index magnitude determines storage, even for a singleton |
| Heaps | O(n) / O(n) | No comparisons during copying. Priority edits O(log n) |
| Partition | O(n) amortized / O(n) | Frozen queries read direct root indices. Writable queries compress paths |

These are algorithmic bounds. They exclude payload work, callbacks and
allocation failures. No timing or speedup is implied. See the
[measurement protocol](../verification/performance.md).

## Design precedents

Scala's optional dequeue pairs the next value with its successor queue.
Telos labels the fields `value` and `rest`. [Scala Queue](https://www.scala-lang.org/api/2.13.16/scala/collection/immutable/Queue.html)
The deque supplies both endpoints behind a FIFO surface, as in the
[Java Deque interface](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Deque.html).
The stack uses the familiar push, peek and pop vocabulary of
[.NET Stack](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.stack-1).
