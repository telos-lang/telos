# Current strategies

`Strategy<T>.draw<P>(drawData: DrawData<P>)` requires `P |= ChoiceProvider`.
Each strategy requests typed decisions through that context. The same strategy
consumes fresh, scripted, and replay providers.

- `IntStrategy`, `BoolStrategy`, `IndexStrategy`, `BytesStrategy`, and
  `TextStrategy` generate primitive values.
- `JustStrategy(value:)` returns a fixed value and records no choices.
  `SampledFromStrategy(values:)` draws an index into a non-empty list and
  shrinks toward its first element.
- `MapStrategy` transforms a result. `FlatMapStrategy` chooses the next strategy
  from a preceding result. `FilterStrategy` discards an inadmissible draw.
- `OptionalStrategy`, `Product2Strategy`, `Product3Strategy`, and
  `ListStrategy` record topology for their parts.
- `SetStrategy(element:, minSize:, maxSize:)` draws a count in
  `[minSize, maxSize]`, then inserts each drawn element into a `Set`. Duplicates
  collapse, so a result below `minSize` distinct members signals `FilterDiscard`.
- `DictionaryStrategy(keys:, values:, minSize:, maxSize:)` draws a count, then
  one key and one value per entry inside an element region with product
  components. A repeated key keeps the last drawn value. A result below
  `minSize` distinct keys signals `FilterDiscard`.
- `OneOfStrategy` draws an integer from zero through the sum of positive
  weights minus one. Cumulative weight intervals choose the branch, and its
  region records the semantic branch index. Replay rejects decisions outside
  the current domain.
- `RecursiveStrategy(base:, expand:, maxDepth:)` scopes the depth limit to
  each expansion. It calls `expand` with the remaining depth and charges one
  unit of the draw's shared size budget. The base supplies the value when depth
  is exhausted, the base branch is selected, or the shared budget is exhausted.

- `MutSetStrategy` and `MutMapStrategy` follow the same count and collapse
  rules as `SetStrategy` and `DictionaryStrategy`, but return mutable
  `MutSet` and `MutMap` values.
- `Tuple2Strategy`, `Tuple3Strategy`, `Record2Strategy`, and `Record3Strategy`
  draw their components in order through `Product2Strategy` or
  `Product3Strategy`, then pass them to a caller-supplied `build` closure. The
  closure constructs the Universe `Tuple` or `Record` value, because labels and
  arity are part of the literal and cannot be chosen at runtime.
- `PackStrategy(positional:, labeled:, build:)` draws two lanes in order, each
  through its own list strategy, then passes both lists to `build`. A labeled
  lane is a `ListStrategy` of `Product2Strategy<Symbol, T, ...>` label/value
  pairs.

The compiler and runtime still have open issues when nested conditional
strategy conformances need their own runtime evidence or construct a native
nested `List`. See the [verification record](../../../docs/spec/next/testing/verification.md).
