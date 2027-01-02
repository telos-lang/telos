# Typed results over an opaque execution handle

[Design index](../README.md) · 13 · Proposed contract

## Typed surface and private representation

Keep the raw entry closed over its arguments and returning `Unit`. The wrapper retains a private generic record. The following are type sketches for Universe. The signatures illustrate existing Telos features and require compiler probes before publication.

```telos
data Transfer<Q, R> {
  Empty
  Request(_ value: Q)
  ResultValue(_ value: R)
}

data Step<Q, R> {
  Suspended(_ request: Q, _ next: Next<Q, R>)
  Returned(_ value: R)
  Failed(_ cause: Raised)
}
```

A `Next<Q, R>` holds a private continuation and the matching transfer record. One operation `resume() -> Result<Step<Q, R>, ResumeError>` consumes a valid turn. Construction pairs the two inside the wrapper. A caller cannot assemble a handle for a different result type. No raw handle or writable transfer record escapes.

## Constructing and driving

- Accept `(Port<Q>) -> R`. Capture previously evaluated entry arguments in that closure using existing [call shapes](../../../../../docs/spec/lang/callables/arguments.md). Preserve ordered and labeled evaluation exactly once. First-entry arguments and subsequent replies have separate owners.
- Create a private record initially empty. On normal return, write `ResultValue(r)` before the raw closure returns `Unit`. On request, write `Request(q)` before calling the suspension primitive. If the primitive refuses, clear the provisional request before propagating the condition.
- A successful suspended stop must match a published request. Extract and clear it before constructing the typed step. Bind the new right to the same record. A normal return requires exactly one result. An uncaught guest failure releases provisional contents and follows [failure transport](../universe/27-failures.md). Refusal before entry preserves the previous right and record.
- Reject a port used outside its active execution or after closure. A raw pause inside a typed wrapper without a matching request is a protocol violation. Preserve the suspended right for controlled cleanup. Do not resume with a fabricated value.

A terminal `R` can itself be `Unit`, `Option<T>`, `Result<T,E>` or an error object. None doubles as an empty sentinel. A legacy manual `call` can observe both intermediate and terminal data, so merely rewriting its result to `R` would be unsound.

## Alternatives and probes

Passing every request through native generic slots would require applied identity on every stop and additional metadata tests. The wrapper needs a cell and possibly an allocation per turn. Preserve this as a correctness reference for [representation experiments](../performance/41-allocation.md).

Probe ordinary closure inference at construction, bound methods with a complete receiver, captured labeled arguments, empty input, nested results and two wrappers with different `R` values on one queue. A mismatched request or result must fail statically. Test a missing explicit annotation separately from generic identity loss. Do not make `Dynamic` an inference fallback.
