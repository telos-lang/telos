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
