# Connecting existing state

Keep a store as the owner of its data. To project one value into the graph, seed a signal from the current snapshot, then update it from the store's subscription callback. Choose an equality policy for that projection. Register the signal before the subscription with `scope.own` so disposal cancels the subscription first.

A plain `RefCell` read creates no dependency. Route changes through a signal at the point where your code commits the update. For values computed from other signals, prefer `Computed` so readers can share the result without a second mutable copy.

`ReactiveScope` and reactive handles implement `state.resources.Disposable`. A subscription from `handle.watch` can belong to a shorter-lived scope than the proxy. Use `scope.own(subscription)` or cancel the subscription explicitly. For a cancellation API that supplies a callback instead of a disposable, register the cancellation operation with `scope.onCleanup`.

Inside an effect, `runtime.onCleanup` releases the previous run's resources before a rerun and on disposal. At root level it registers scope cleanup. The [ownership tests](../tests/src/scope_test.telos) show both lifetimes.
