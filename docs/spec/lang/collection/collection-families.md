# Collection Families

This page indexes the source-visible collection types and states the rules
shared by the mutable hash-keyed families. Each type page owns its complete
contract. Physical representation, allocation, and tracing belong to the VM
specifications. The canonical iteration protocols are owned by
[`Iterators and Iterables`](../../../specs/iterator.md).

## Collection types

| Type | Role | Specification |
| --- | --- | --- |
| `Array<T>` | Proposed fixed-size mutable sequence target | [`Array.md`](Array.md) |
| `Bag<T>` | Persistent immutable multiset | [`Bag.md`](Bag.md) |
| `Bijection<K,V>` | Persistent immutable partial bijection | [`Bijection.md`](Bijection.md) |
| `Bound<T>` | Interval endpoint support value | [`Bound.md`](Bound.md) |
| `Buffer<T>` | Bounded mutable construction sequence | [`Buffer.md`](Buffer.md) |
| `Bytes` | Mutable sequence of octets | [`Bytes.md`](Bytes.md) |
| `Entry<K,V>` | Proposed immutable key/value association value | [`Entry.md`](Entry.md) |
| `IndexedDict<K,V>` | Mutable ordered mapping with keyed and positional access | [`IndexedDict.md`](IndexedDict.md) |
| `Interval<T>` | Generic interval support value | [`Interval.md`](Interval.md) |
| `List<T>` | Mutable, dynamically resizable sequence | [`List.md`](List.md) |
| `Map<K,V>` | Mutable mapping with deterministic encounter order | [`Map.md`](Map.md) |
| `MutableBag<T>` | Mutable multiset with exact member counts | [`MutableBag.md`](MutableBag.md) |
| `OrderedSet<T>` | Mutable set that preserves encounter order | [`OrderedSet.md`](OrderedSet.md) |
| `Range` | Lazy numeric interval and iteration source | [`Range.md`](Range.md) |
| `RangeMap<K,V>` | Persistent mapping from disjoint intervals to values | [`RangeMap.md`](RangeMap.md) |
| `Set<T>` | Mutable collection of unique members | [`Set.md`](Set.md) |
| `Slice<T>` | Read-only view over a fixed sequence range | [`Slice.md`](Slice.md) |
| `Vector<T,N>` | Proposed immutable sequence target with static extent | [`Vector.md`](Vector.md) |

`Bound<T>` and `Interval<T>` define interval endpoints and regions used by
`RangeMap`; they are supporting value types, not collection implementations.
Tuple and Record are immutable structural products, owned by
[`structural-products.md`](../../../specs/structural-products.md) and
[`tuple-and-record-typing.md`](../../../specs/tuple-and-record-typing.md).
Path, stream, and resource APIs are owned by
[`io.md`](../../../specs/io.md).

## Choosing a collection

Choose by the operations and identity the program needs:

| Need | Type | Distinction |
|---|---|---|
| Grow or shrink an indexed sequence | [`List<T>`](List.md) | Mutable size and elements. |
| Keep a runtime sequence's size fixed while replacing elements | [`Array<T>`](Array.md) | Mutable elements, fixed extent. |
| Keep an immutable sequence at a type-level extent | [`Vector<T, N>`](Vector.md) | Immutable; `N` is part of the applied type. |
| Build a sequence within a caller-supplied bound | [`Buffer<T>`](Buffer.md) | Mutable initialized prefix; capacity is a limit. |
| Read a fixed range without copying | [`Slice<T>`](Slice.md) | Retained read-only view over supported storage. |
| Store octets or cross a text encoding boundary | [`Bytes`](Bytes.md) | Byte values; UTF-8 validity is checked only when decoding. |
| Traverse numeric endpoints lazily | [`Range`](Range.md) | Numeric interval with separate iteration and slicing rules. |
| Look up values by unique keys | [`Map<K,V>`](Map.md) | Mutable keyed mapping with insertion-order traversal. |
| Keep keyed entries in a positional order | [`IndexedDict<K,V>`](IndexedDict.md) | Key and position are separate coordinates. |
| Require unique keys and unique values | [`Bijection<K,V>`](Bijection.md) | Persistent partial one-to-one mapping. |
| Map disjoint regions of an ordered domain | [`RangeMap<K,V>`](RangeMap.md) | Persistent interval mapping. |
| Track unique membership | [`Set<T>`](Set.md) | Mutable membership; equality ignores encounter order. |
| Track unique members whose order is meaningful | [`OrderedSet<T>`](OrderedSet.md) | Mutable membership with positional operations. |
| Track repeated occurrences persistently | [`Bag<T>`](Bag.md) | Immutable multiplicities. |
| Track repeated occurrences in place | [`MutableBag<T>`](MutableBag.md) | Mutable multiplicities. |

[`Bound<T>`](Bound.md) and [`Interval<T>`](Interval.md) support interval
operations and `RangeMap`; they are value types rather than general-purpose
collections. [`Entry<K,V>`](Entry.md) remains a proposed association type.
Homogeneous bracket syntax selects among List, Array, and Vector according to
[`Sequence Literals`](sequence-literals.md); it does not select the other
sequence-shaped types.

## Shared mutable hash-keyed rules

`MutableBag<T>`, `IndexedDict<K,V>`, and `OrderedSet<T>` are mutable `Collection`
and `Iterate` implementations. Their generic parameters are invariant. They
use Telos `hash` and `==` for membership and key comparison, including the
existing numeric SameValueZero key rule. These APIs add no `Hashable` or
`Comparable` requirement. A mutable collection instance cannot serve as a key
or member in a hash-keyed collection because its contents may change while
stored. The per-type pages for `List`, `Array`, `Buffer`, `Slice`, `Map`, `Set`,
and `Bytes` state the same key restriction where it applies.

Operations in these three families that compare a candidate key or member
invoke user `hash` and `==` without holding a heap borrow across the callback.
Callback errors propagate. A callback may read the collection being inspected;
structural mutation of that receiver is rejected for the duration of key
inspection. `IndexedDict` permits a value-only overwrite during key inspection.
Side effects on other objects are not rolled back if the collection operation
later fails. The operation validates and prepares its update before publishing
it coherently.

Iterators over these mutable collections are independent live positional
traversals. Each `next` observes current source contents at its current
position, so changes between calls may affect later results. Iterators retain
their source. `MutableBag`'s expanded iterator snapshots the count for a
distinct entry when it reaches that entry, emits that many copies, and then
continues at later positions without materializing the expanded bag.

For equality, these three mutable hash-keyed families copy each operand's
logical contents into GC-rooted snapshots before the first user equality
callback. The comparison reads those snapshots throughout. Callback mutations
may commit to the live collections, but they do not change the in-progress
comparison; callback errors propagate.

## Errors and publication

The family APIs use the existing `ArgumentError`, `KeyError`, `IndexError`,
`DuplicateKeyError`, `BijectionConflictError`, and `Result` conventions.
Type-specific errors are described by their owners: [`Bijection`](Bijection.md),
[`Interval`](Interval.md), and [`RangeMap`](RangeMap.md).

User callback errors propagate unchanged. Failed validation, duplicate,
conflict, overlap, callback, or integer-policy checks publish no partial
collection result.
