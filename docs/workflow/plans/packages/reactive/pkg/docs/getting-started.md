# A scoped counter

Use the [staged package commands](../README.md) to run the examples. A local consumer can add a path dependency on this directory's parent, `reactive/pkg`, in its Archon manifest.

```telos
from reactive import Signal, Computed, EffectHandle, ReactiveRuntime, ReactiveScope

let rt = ReactiveRuntime.current
let count = Signal<Int>.of(1)
let doubled = Computed<Int>.of(|| { count.get() * 2 })
let owner = rt.createRoot(|scope: ReactiveScope| {
  scope.own(count)
  scope.own(doubled)
  let _ = EffectHandle.create(|| { print(doubled.get()) })
  scope
})

rt.batch(|| {
  count.set(2)
  count.set(3)
})
owner.dispose()
```

The observer runs once immediately and prints `2`. The two writes then produce one more line, `6`. The effect joins the active scope automatically. Register plain signals and computed values with `scope.own` when the scope owns them. Register the sources first so reverse disposal releases consumers first.

A root survives a successful callback. Return its scope if you need to end its lifetime later. A throwing root callback disposes the scope. Scope disposal visits child scopes, cleanup callbacks and owned resources in that order, reversing each group.

## Reads and writes

- `get()` records the read in the active effect or computation. A rerun replaces that list, so a branch can stop observing an input.
- `peek()` returns the current value without subscribing the caller. `rt.untracked` extends that rule to a block. Computed evaluators still reject writes.
- `Signal.of` and `Computed.of` use structural equality for types that satisfy `Eq`. Use `byIdentity` for unconstrained values. Use `Signal.withPolicy` or `inRuntime` to choose a custom predicate or `AlwaysNotify`.
- `batch` delays observers. Writes remain committed if the outer body throws. Pending notifications from that failed batch are discarded. A subsequent write can trigger a fresh flush.

For isolated graphs, use `ReactiveRuntime()` and the `inRuntime` constructors consistently. A read from another runtime does not connect the graphs. The [diamond example](../examples/counter_diamond.telos) shows early cutoff when a projection stays equal.
