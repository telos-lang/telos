# `Bag<T>`

`Bag<T>` is a persistent immutable multiset implementation of `Collection`
and `Iterate`. It records an exact positive integer multiplicity for each
distinct member.

| Selector | Contract |
|---|---|
| `new() -> Self` | Construct an empty bag. |
| `from<I>(_ source: I) -> Self` | Construct by counting occurrences from an `Iterate<T>`. |
| `size`, `totalCount -> Int` | Exact total occurrence count across all distinct members. |
| `distinctCount -> Int` | Number of distinct members stored. |
| `count(_ value: T) -> Int` | Exact multiplicity, or zero when absent. |
| `contains(_ value: T) -> Bool` | Whether multiplicity is strictly positive. |
| `adding(_ value: T) -> Self` | Return new Bag with `count(value) + 1`. |
| `adding(_ value: T, count n: Int) -> Self` | Return new Bag with `count(value) + n`; zero is identity; negative raises `ArgumentError`. |
| `removing(_ value: T) -> Self` | Return new Bag with `count(value) - 1`; absence is identity. |
| `removing(_ value: T, count n: Int) -> Self` | Return new Bag with `count(value) - n`; excess saturates at zero; zero is identity; negative raises `ArgumentError`. |
| `+(_ other: Self) -> Self` | Additive multiset sum (`count = countA + countB`). |
| `union(_ other: Self) -> Self` | Maximum multiplicity combination (`count = max(countA, countB)`). |
| `intersection(_ other: Self) -> Self` | Minimum multiplicity combination (`count = min(countA, countB)`). |
| `difference(_ other: Self) -> Self` | Truncated multiset subtraction (`count = max(0, countA - countB)`). |
| `==(_ other: Dynamic) -> Bool` | Multiplicity equality independent of insertion or internal traversal order. |
| `hash -> Int` | Order-independent value hash based on member and count pairs. |
| `iter -> BagIter<T>` | Lazy iterator yielding each occurrence in accordance with member multiplicity. |
| `entries -> Array<(value: T, count: Int)>` | Snapshot array of labeled distinct value and count pairs. |

## Reading multiplicities

A Bag records how many times each distinct member occurs, without assigning
meaning to the order in which those occurrences were added. For example, a bag
with counts `red: 2` and `blue: 1` iterates three values; its `distinctCount`
is two and its `totalCount` is three. This makes Bag useful when repeated
membership matters but positions and in-place updates do not.

`Bag<T>` and [`MutableBag<T>`](MutableBag.md) expose the same multiset idea
with different update models. Bag operations return a new value and preserve
the old one; MutableBag operations update one receiver. Neither type is a
sequence indexed by occurrence position.
