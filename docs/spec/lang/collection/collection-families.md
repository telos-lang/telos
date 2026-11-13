# Collection Families

This page indexes Telos collection-family specifications and defines rules
shared by the mutable hash-keyed families. Each type page owns that type's
complete behavior. The common `Iterate` and `Iter` contracts are defined in
the [iterator specification](../../../specs/iterator.md); the VM collection
specification owns physical representation and tracing.

## Type specifications

| Type | Role | Specification |
|---|---|---|
| `MutableBag<T>` | Mutable multiset with exact member counts | [`MutableBag.md`](MutableBag.md) |
| `IndexedDict<K,V>` | Mutable ordered mapping with keyed and positional access | [`IndexedDict.md`](IndexedDict.md) |
| `OrderedSet<T>` | Mutable set that preserves encounter order | [`OrderedSet.md`](OrderedSet.md) |
| `Bag<T>` | Persistent immutable multiset | [`Bag.md`](Bag.md) |
| `Bijection<K,V>` | Persistent immutable partial bijection | [`Bijection.md`](Bijection.md) |
| `Bound<T>` | Included, excluded, or unbounded interval endpoint | [`Bound.md`](Bound.md) |
| `Interval<T>` | Generic interval over an ordered domain | [`Interval.md`](Interval.md) |
| `RangeMap<K,V>` | Persistent mapping from disjoint intervals to values | [`RangeMap.md`](RangeMap.md) |

## Shared mutable hash-keyed rules

`MutableBag<T>`, `IndexedDict<K,V>`, and `OrderedSet<T>` are mutable
`Collection` and `Iterate` implementations. Their generic parameters are
invariant. They use Telos `hash` and `==` for membership and key comparison,
including the existing numeric SameValueZero key rule. These APIs add no
`Hashable` or `Comparable` requirement. A mutable collection instance cannot
serve as a key or member in a hash-keyed collection because its contents may
change while stored.

Operations that compare a candidate key or member invoke user `hash` and `==`
without holding a heap borrow across the callback. Callback errors propagate.
A callback may read the collection being inspected; structural mutation of
that receiver is rejected for the duration of key inspection. `IndexedDict`
permits a value-only overwrite during key inspection. Side effects on other
objects are not rolled back if the collection operation later fails. The
operation validates and prepares its update before publishing it coherently.

Iterators over these mutable collections are independent live positional
traversals. Each `next` observes current source contents at its current
position, so changes between calls may affect later results. Iterators retain
their source. `MutableBag`'s expanded iterator snapshots the count for a
distinct entry when it reaches that entry, emits that many copies, and then
continues at later positions without materializing the expanded bag.

For equality, the mutable hash-keyed families copy each operand's logical
contents into GC-rooted snapshots before the first user equality callback. The
comparison reads those snapshots throughout. Callback mutations may commit to
the live collections, but they do not change the in-progress comparison;
callback errors propagate.

## Errors and publication

The family APIs use the existing `ArgumentError`, `KeyError`, `IndexError`,
`DuplicateKeyError`, `BijectionConflictError`, and `Result` conventions.
Type-specific errors are described by their owners: [`Bijection`](Bijection.md),
[`Interval`](Interval.md), and [`RangeMap`](RangeMap.md).

User callback errors propagate unchanged. Failed validation, duplicate,
conflict, overlap, callback, or integer-policy checks publish no partial
collection result. Existing `Map`, `Set`, and numeric `Range` contracts remain
owned by their respective specifications.
