# Current strategies

`Strategy<T>.draw<P>(drawData: DrawData<P>)` requires `P |= ChoiceProvider`.
Each strategy requests typed decisions through that context. The same strategy
consumes fresh, scripted, and replay providers.

- `IntStrategy`, `BoolStrategy`, `IndexStrategy`, `BytesStrategy`, and
  `TextStrategy` generate primitive values.
- `MapStrategy` transforms a result. `FlatMapStrategy` chooses the next strategy
  from a preceding result. `FilterStrategy` discards an inadmissible draw.
- `OptionalStrategy`, `Product2Strategy`, `Product3Strategy`, and
  `ListStrategy` record topology for their parts.
- `OneOfStrategy` draws an integer from zero through the sum of positive
  weights minus one. Cumulative weight intervals choose the branch, and its
  region records the semantic branch index. Replay rejects decisions outside
  the current domain.
- `RecursiveStrategy(base:, expand:, maxDepth:)` scopes the depth limit to
  each expansion. It calls `expand` with the remaining depth and charges one
  unit of the draw's shared size budget. The base supplies the value when depth
  is exhausted, the base branch is selected, or the shared budget is exhausted.

The compiler and runtime still have open issues when nested conditional
strategy conformances need their own runtime evidence or construct a native
nested `List`. See the [verification record](../../../docs/spec/next/testing/verification.md).
