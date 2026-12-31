# Choosing a reactive API

| Starting point | API | Lifetime |
|---|---|---|
| A value your code owns | `Signal<T>`, `Computed<T>`, `EffectHandle` | Dispose each node or give it to a scope. Effects attach to the active scope automatically. |
| An existing object | `reactive<S, T>(of: target)` | Keep the returned handle or construct the pair in a root. |
| A consumer that should only read | `signal.asReadOnly`, `computed.asReadOnly` or a concrete `Capability.attenuate<Reader, Surface>` | The underlying source or proxy must stay live. |
| A pure service | `signalize<S, T>(of: target)` | Each call creates a read-only result owned by the active or selected scope. |
| A pure service whose results you dispose yourself | `Proxy.transforming` with `ComputedResults` | Each call creates a fresh computed result. Read it repeatedly or dispose it when finished. |
| A nominal class | `@reactive`, `@computed`, `@action`, `@untracked` | Properties track and getters cache per receiver. Attributes use `ReactiveRuntime.current`. |

The [pricing service](../examples/transform_pricing_pipeline.telos) captures the arguments at call time. The service runs when the result is read. Any signal reads inside the service then belong to that computation. Reuse the returned computed value to reuse its cache. `TransformOptions.default` compares results by identity. Use `.with(useStructuralEq: true)` for structural equality or `.with(scope: owner)` to select an explicit owner.

The [profile](../examples/attr_nominal_profile.telos) keeps its class identity while its attributed properties join the graph. The [checkout](../examples/ecom_checkout_showcase.telos) combines the modes in one action. Generic read-only views, `observable` and lifted pipeline arguments still have [open contracts](../../STATUS.md). Declare `@reactive` properties at one level of a class hierarchy only. The [attribute notes](../src/attr/README.md) explain the toolchain defect.
