# `Interval<T>`

`Interval<T>` represents a generic interval over an ordered domain using a
lower and an upper [`Bound<T>`](Bound.md):

```telos
data Interval<T>(_ lower: Bound<T>, _ upper: Bound<T>)
```

Its semantics are independent of numeric, progression, and slicing
[`Range`](Range.md).

## Validity and emptiness

| State | Condition |
|---|---|
| Valid and nonempty | The lower bound precedes the upper bound, or the finite endpoint values are equal and both endpoints are `Included`, forming a singleton `[x, x]`. |
| Valid and empty | The finite endpoint values are equal and at least one endpoint is `Excluded`, as in `[x, x)`, `(x, x]`, or `(x, x)`. |
| Invalid | The finite lower value is greater than the upper value, or the endpoint comparison is `Ordering::Unordered`. |

## Operations

| Selector | Contract |
|---|---|
| `lower -> Bound<T>` | Lower endpoint bound. |
| `upper -> Bound<T>` | Upper endpoint bound. |
| `isValid -> Bool` | Whether the interval is mathematically valid (not descending or unordered). |
| `isEmpty -> Bool` | Whether the interval contains zero points. |
| `contains(_ point: T) -> Bool` | Point containment: the point satisfies both endpoint tests. An included lower bound allows `p >= x`, an excluded lower bound requires `p > x`; an included upper bound allows `p <= y`, and an excluded upper bound requires `p < y`. An unbounded endpoint imposes no test. |
| `overlaps(_ other: Interval<T>) -> Bool` | True iff both intervals are valid, nonempty, and share at least one point. |
| `intersection(_ other: Interval<T>) -> Option<Interval<T>>` | Intersection uses the greater lower bound and lesser upper bound. Returns `Some(interval)` when the result is valid and nonempty; otherwise `None`. |
| `touchesWithoutGap(_ other: Interval<T>) -> Bool` | True iff the intervals are disjoint and meet at a common boundary included by one interval and excluded by the other, as with `[a, b)` and `[b, c]`. |
| `unionIfContiguous(_ other: Interval<T>) -> Option<Interval<T>>` | If the intervals overlap or touch without a gap, return the interval spanning the lesser lower bound through the greater upper bound; otherwise return `None`. |
| `==(_ other: Dynamic) -> Bool` | Value equality of bounds. |
| `hash -> Int` | Deterministic hash over endpoint bounds. |

`InvalidIntervalError` is an `ArgumentError`. It reports descending finite
bounds, unordered endpoint comparisons, and operations that require a
nonempty interval but receive an empty one.

[`RangeMap<K,V>`](RangeMap.md) uses valid, nonempty intervals as its key
regions.

## Boundary examples

For equal finite endpoints `x`, `[x, x]` contains the single point `x`, while
`[x, x)`, `(x, x]`, and `(x, x)` are valid empty intervals. Reversing the
endpoints makes the interval invalid rather than empty. These cases let callers
distinguish an empty region from a malformed one before using it as a
`RangeMap` key. Numeric or sequence indexing ranges have separate contracts in
[`Range`](Range.md).
