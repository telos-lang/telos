# Reactive for Telos

This staged package combines signals, computed values, effects and typed proxies in one synchronous graph. A write marks dependent nodes. A read checks their input versions and recomputes only the values that need it. Effects run after the outer batch completes.

The [implementation record](../STATUS.md) distinguishes the runnable modules from the [full surface](../spec/README.md). The generic view, observable and pipeline factories are present as Telos source. The default module roots keep the usable library buildable on this toolchain. The [contract runner](tests/README.md) exposes the remaining modules in disposable providers and reports the first failure for each consumer. The [upstream plan](../upstream/REACTUP.C1.P1.md) covers activation. The package has local dependencies in this checkout. From the repository root, use its Archon binary and Universe artifact together.

```sh
export ARCHON_TOOLCHAIN="$PWD"
export ARCHON="$PWD/target/debug/archon"
cd docs/workflow/plans/packages/reactive/pkg
"$ARCHON" check --locked --offline
"$ARCHON" run --example counter_diamond --locked --offline
"$ARCHON" run --example ecom_checkout_showcase --locked --offline
```

[Start with a signal](docs/getting-started.md), [choose a mode](docs/choosing-a-mode.md), [observe a proxy](docs/proxy-and-selectors.md) or [connect existing state](docs/migrating-from-state.md).

| Module | Use |
|---|---|
| [reactive.graph](src/graph/README.md) | Create a runtime, signals, computed values and effects. |
| [reactive.core](src/core/README.md) | Choose an equality policy and express read or write requirements. |
| [reactive.scope](src/scope/README.md) | Group lifetimes and register cleanup. |
| [reactive.error](src/error/README.md) | Handle graph errors by type. |
| [reactive.proxy](src/proxy/README.md) | Observe property and subscript changes through a typed surface. |
| [reactive.transform](src/transform/README.md) | Lift a protocol's calls into lazy read-only or disposable results. |
| [reactive.attr](src/attr/README.md) | Track properties, memoize getters, batch actions and suppress tracking on nominal classes. |

See [examples](examples/README.md), [test commands](tests/README.md) and [benchmarks](bench/README.md) for the runnable targets.
