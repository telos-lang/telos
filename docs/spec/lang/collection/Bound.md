# `Bound<T>`

`Bound<T>` represents an endpoint of a generic interval. It has three semantic
states:

```telos
data Bound<T> {
  Unbounded
  Included(value: T)
  Excluded(value: T)
}
```

`Unbounded` has no fixed position independent of endpoint role. As a lower
bound it represents $-\infty$; as an upper bound it represents $+\infty$.
`LowerBound<T>` and `UpperBound<T>` are aliases of `Bound<T>` and add no
separate endpoint semantics.

## Endpoint ordering

Finite endpoint values are compared with Telos's canonical bilateral `<=>`
comparison. The endpoint kind supplies tie-breaking when finite values are
equal:

| Context | Endpoint order |
|---|---|
| Lower bound | `Unbounded < Included(x) < Excluded(x)` |
| Upper bound | `Excluded(x) < Included(x) < Unbounded` |

For equal finite values, `Included(x)` precedes `Excluded(x)` as a lower bound;
`Excluded(x)` precedes `Included(x)` as an upper bound. A finite comparison
that yields `Ordering::Unordered` raises `InvalidIntervalError` when used to
establish interval ordering.

[`Interval<T>`](Interval.md) combines lower and upper bounds to represent a
region; [`RangeMap<K,V>`](RangeMap.md) uses intervals as keys.
