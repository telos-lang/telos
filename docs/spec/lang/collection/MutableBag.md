# `MutableBag<T>`

`MutableBag<T>` is a mutable multiset. It records a positive exact integer
multiplicity for each distinct member. Its `size` and `totalCount` are the
total number of occurrences; `distinctCount` is the number of distinct
members. Empty counts are zero.

`from<I>(_ source: I)` consumes an `Iterate` of `T` in source order and counts
repeated equal values. It stops at the first iteration, hash, equality, or
count error.

| Selector | Contract |
|---|---|
| `new() -> Self` | Construct an empty bag. |
| `from<I>(_ source: I) -> Self` | Construct by counting each source occurrence. |
| `size`, `totalCount -> Int` | Exact total occurrence count. |
| `distinctCount -> Int` | Number of stored distinct members. |
| `count(_ value: T) -> Int` | Exact multiplicity, or zero when absent. |
| `contains(_ value: T) -> Bool` | Whether multiplicity is positive. |
| `add(_ value: T) -> Self` | Add one occurrence. |
| `add(_ value: T, count n: Int) -> Self` | Add `n`; zero is a no-op; a negative count raises `ArgumentError`. |
| `remove(_ value: T) -> Self` | Remove up to one occurrence; absence is a no-op. |
| `remove(_ value: T, count n: Int) -> Self` | Remove up to `n`; excess saturates at zero; zero is a no-op; negative raises `ArgumentError`. |
| `clear -> Unit` | Remove all members and counts. |
| `iter -> MutableBagIter<T>` | Iterate every occurrence in first-admission order under the shared live-iteration rule. |
| `entries -> MutableBagEntriesView<T>` | Live positional view of labeled `(value: T, count: Int)` entries in first-admission order. |
| `==(_ other: Self) -> Bool` | Compare multiplicity functions independent of encounter order. |

Only positive counts are stored. Total count is the exact sum of entry counts.
Count and total arithmetic obey the active VM integer policy; failure leaves
the receiver's content and indices unchanged. Equality is multiplicity-based
and uses key/member equality, not order.

The shared hashing, callback, iteration, and equality rules are defined in
[`collection-families.md`](collection-families.md).

## Counts and traversal

The bag stores one entry per distinct member, but `iter` expands each entry
into its occurrence count. For example, counts `red: 2` and `blue: 1` produce
three iteration results and two entries. The `entries` view exposes the
distinct member/count pairs directly when an algorithm needs counts without
expanding them. Use [`Bag<T>`](Bag.md) when those count changes should instead
produce persistent values.
