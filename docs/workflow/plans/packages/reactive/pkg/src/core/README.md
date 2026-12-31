# `reactive.core`

The M1 contract is in [../../../spec/core-types-and-errors.md](../../../spec/core-types-and-errors.md) §§1–4.

## Source files

| File | Responsibility |
|---|---|
| `identity.telos` | Phantom domain tags (`SignalTag`, `ComputedTag`, `EffectTag`, `ScopeTag`, `ProxyNodeTag`), `SlotKey` aliases, `SourceId`, `SubscriberId`. |
| `clock.telos` | `RuntimeId`, `Epoch` monotonic logical clock and `NodeState` (`Clean \| Check \| Dirty`) transition lattice. |
| `policy.telos` | `EqPolicy<T>` (`Structural \| Identity \| Custom \| AlwaysNotify`). |
| `traits.telos` | Capability-separated `ReadSignal<T>` and `WriteSignal<T>` traits. |
