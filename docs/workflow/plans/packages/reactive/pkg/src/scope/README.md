# `reactive.scope`

The M1 contract is in [../../../spec/graph-and-propagation.md](../../../spec/graph-and-propagation.md) §4.

## Source files

| File | Responsibility |
|---|---|
| `scope.telos` | `ReactiveScope` hierarchical ownership node implementing `state.resources.Disposable`, child scope LIFO teardown, `onCleanup`, and `own(_ resource: Disposable)`. |
