# Observing an existing object

In the [cart example](../examples/proxy_cart.telos), the factory returns the surface and a separate control handle. A protocol can narrow the surface. The concrete target must satisfy that protocol at the creation site.

```telos
let (cart, handle) = reactive<Cart::Surface, Cart>(of: Cart())
let sub = handle.watch(SelectorPattern(#[...]=(_)), |sel: Selector, args: Any| {
  print(sel)
})
cart["book"] = 15
sub.cancel()
handle.dispose()
```

A tracked read of `cart["book"]` subscribes only to that key. Changing `cart["pen"]` leaves the computation alone. An effect reading `handle.version` observes every successful intercepted write. Untracked reads create no member signals. Use `ProxyOptions.default.with(trackSubscripts: false)` if every index should share one dependency.

Choose `SelectorPattern.from(#items=(_))` for one setter, `SelectorPattern(#_=(_))` for all named setters, or `SelectorPattern(#[...]=(_))` for subscript writes. The callback receives the setter selector and its argument tuple, including the assigned value. A batch delivers one event per successful write. Watchers run from a snapshot. Cancellation or registration inside a callback affects subsequent waves. A throwing watcher abandons the remaining callbacks and preserves committed writes.

The default query patterns match the `get`, `is` and `compute` selector families. Configure other families with `.with(queryPattern: SelectorPattern(#lookup...))`. Other methods batch their inner reactive writes. Direct mutations through a raw alias or a target's own unmediated field stores bypass interception. Route observable writes through the proxy or use explicit signal fields. Returned children keep their identity. Wrap a child explicitly if it needs its own tracking.

For a live read surface, name a concrete reader protocol containing only the getters and safe methods the consumer needs. The [confinement example](../examples/readonly_confinement.telos) passes it to `Capability.attenuate`. The VM rejects erased writes. Archon currently accepts two static write fixtures that should fail, so the [compiler checks](../tests/README.md) remain necessary.
