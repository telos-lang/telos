# `RangeMap<K,V>`

`RangeMap<K,V>` is a persistent, immutable mapping from pairwise-disjoint,
valid, nonempty [`Interval<K>`](Interval.md) regions to values of type `V`.

## Invariants

1. Stored intervals are pairwise non-overlapping.
2. A point belongs to at most one stored interval.
3. Point lookup traverses a balanced persistent tree in $O(\log n)$ time.
4. Each update returns a new root. Structural sharing preserves older map
   versions.
5. Endpoint keys retain stable ordering-relevant observable state for as long
   as a `RangeMap` retains them.

## Selectors and contracts

| Selector | Contract |
|---|---|
| `new() -> Self` | Construct an empty `RangeMap`. |
| `size -> Int` | Number of stored disjoint interval entries. |
| `isEmpty -> Bool` | Whether the map contains zero entries. |
| `get(_ point: K) -> Option<V>` | Find the unique interval containing `point` and return `Some(value)`, or `None`. $O(\log n)$ complexity. |
| `containsPoint(_ point: K) -> Bool` | True iff `get(point)` is `Some(_)`. |
| `inserting(_ interval: Interval<K>, _ value: V) -> Self` | Insert `interval -> value`. An invalid or empty interval raises `InvalidIntervalError`; overlap with an existing entry raises `RangeOverlapError`. Adjoining non-overlapping intervals are permitted. |
| `removing(_ interval: Interval<K>) -> Self` | Subtract coverage of `interval`: discard fully covered entries, truncate partially covered entries, or split an entry into left and right remainders. An empty interval is the identity; an invalid interval raises `InvalidIntervalError`. |
| `overlaying(_ interval: Interval<K>, _ value: V) -> Self` | Replace the mapping over `interval` with `value`, preserving unaffected remainders outside it. Cost is $O(\log n + k)$ for `k` overlapped entries. An empty interval is the identity; an invalid interval raises `InvalidIntervalError`. |
| `iter -> RangeMapIter<K,V>` | In-order traversal by canonical lower bound, yielding labeled `(interval: Interval<K>, value: V)` tuples. |
| `entries -> Array<(interval: Interval<K>, value: V)>` | Snapshot array of in-order logical entries. |
| `==(_ other: Dynamic) -> Bool` | Extensional equality: identical normalized logical entries in canonical order, independent of internal tree topology. |
| `hash -> Int` | Deterministic fold over normalized logical entries. |

`RangeOverlapError` is an `ArgumentError`. `inserting` raises it when the
requested interval overlaps a stored entry.

## Normalization and coalescing

When adjacent entries have Telos-equal values (`v1 == v2`) and their intervals
touch without an unmapped gap, they are coalesced into one entry spanning the
union of the two intervals. Adjacent intervals with a gap remain separate.

The endpoint and interval contracts used by `RangeMap` are specified in
[`Bound.md`](Bound.md) and [`Interval.md`](Interval.md).

## Mapping regions

RangeMap associates values with whole regions rather than with every point
individually. A lookup asks which stored interval contains the point; inserting
an overlapping region is an error, while `overlaying` deliberately replaces
the covered portion and retains any uncovered remainders. This supports
piecewise mappings over an ordered domain without enumerating that domain.
Empty intervals have no coverage and therefore do not create entries during
removal or overlay.
