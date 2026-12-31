# `reactive.graph`

The M1 contract is in [../../../spec/graph-and-propagation.md](../../../spec/graph-and-propagation.md).

## Source files

| File | Responsibility |
|---|---|
| `runtime.telos` | `ReactiveRuntime`, 3-color push invalidation, lazy pull/verify, effect flush loop, `batch`, `untracked`, `createRoot`, `onCleanup`. |
| `signal.telos` | `Signal<T>` wrapper implementing `ReadSignal<T>`, `WriteSignal<T>`, and `Disposable`, plus `asReadOnly` and the `ReadOnlySignal<T>` handle it returns. |
| `computed.telos` | `Computed<T>` lazy memoized node implementing `ReadSignal<T>` and `Disposable` with early cutoff, cycle detection and `asReadOnly`. |
| `effect.telos` | `EffectHandle` implementing `Disposable` with `onCleanup` registration and scope attachment. |
| `internal.telos` | Tracking frames, ordered dependency edges, effect entries and protocols for the graph arenas. |
