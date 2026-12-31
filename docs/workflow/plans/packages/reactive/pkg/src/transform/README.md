# reactive.transform

[signalize](signalize.telos) lifts every call of a protocol `S`. Each call returns a lazy, memoized `ReadOnlySignal<T>`. The transformation keeps the typed arguments and repeats the source send whenever an input read by that send changes. [TransformOptions](options.telos) chooses the owner and the result equality policy.

```telos
let view = signalize<Quotes, Desk>(of: desk)
let quote = view.price(4, extra: 1)
quote.get()
```

The returned handle can read and peek. It cannot write or dispose. Create results inside a root or pass `.with(scope: owner)`, since the owning scope is the only way to release them. [ComputedResults](results.telos) is the alternative for callers that manage lifetimes themselves. It maps each result to a disposable `Computed<T>`, as in the [pricing example](../../examples/transform_pricing_pipeline.telos).

Let Archon infer the type of the view. Annotating the call, as in `let view: Signalized<Quotes> = signalize<Quotes, Desk>(of: desk)`, compiles and then fails with an undefined variable. The [context fixture](../../tests/contracts/transformed_context_test.telos) reproduces this without the package.

[Signalized and ReactivePipeline](types.telos) use the `ReadOnlySignal` class for each lifted slot because a surface slot needs a value type and `ReadSignal` is a trait. [LiftingTransformer](pipeline.telos) lowers mapped arguments inside the computation. Archon still requires identity argument maps and Universe has no `LowerArguments`, so the [module root](.telos) leaves `liftPipeline` out. From `pkg`, run `python3 tests/verify_contracts.py pipeline_test` to compile it in an isolated provider.
