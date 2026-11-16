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

## Reading endpoint states

`Included(x)` makes `x` part of the interval when it is used as that endpoint;
`Excluded(x)` places the boundary at `x` while leaving `x` outside. The same
finite value therefore has different endpoint order depending on whether it is
the lower or upper side, as shown above. `Unbounded` is interpreted only after
the endpoint's role is known, so the value itself does not store a positive or
negative infinity.
