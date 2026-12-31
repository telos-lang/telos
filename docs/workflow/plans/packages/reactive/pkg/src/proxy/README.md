# reactive.proxy

[Factory overloads](factory.telos) require a protocol and a target implementing it. They return the promised surface and a separate [handle](handle.telos). The handle controls batching, version reads, subscriptions and disposal. It joins the active scope.

The [interceptor](interceptor.telos) dispatches five selector kinds. [Dependency keys](dep_key.telos) pair setter and getter selectors and preserve the index tuple. A member signal appears on the first tracked read. A successful write updates that signal if present and advances the proxy's version. The [options](options.telos) select the query pattern, action batching and subscript granularity. [Watchers](watchers.telos) receive batched write tuples in registration order.

A subscript assignment adds its value after the positional indices and before the labeled indices. The key drops that value and keeps the original labeled tuple. A different index or label has its own key. See [the guide](../../docs/proxy-and-selectors.md) for shallow child composition.

## Additional implementation modules

[Controls](controls.telos) defines the exported `ObservableSurface` and `Observable<S>` merge. [The observable factory](observable.telos) constructs a forwarding carrier, registers one proxy node and shares its handle with [the interceptor](observable_interceptor.telos). The three exact control arms remain local. Ordinary sends go through the same five-way interceptor as `reactive`.

[Read-only views](readonly.telos) attenuate a surface with both setter families removed, or an explicit protocol for narrower access. Removing setters alone retains action methods. [The concrete example](../../examples/readonly_confinement.telos) works today.

The normal [module root](.telos) leaves the generic constructors out until the [upstream proof and forwarding gates](../../../upstream/REACTUP.C1.P1.md#g2--read-capabilities) pass. From `pkg`, use `python3 tests/verify_contracts.py readonly_api_test observable_test` to compile those implementations and their consumers.
