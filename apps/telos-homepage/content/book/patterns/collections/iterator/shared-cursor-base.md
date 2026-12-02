# Shared Cursor Base

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Factor terminal-state behavior without entangling independent traversal algorithms.

## Design

Define the shared state machine first: active, terminal; only active next may poll. A future reusable base can own the transition while subclasses supply production. Existing TakeIter demonstrates the repeated _done pattern, not a shared base API.

### Cursor exhaustion is sticky

![Cursor exhaustion is sticky](diagrams/sticky-exhaustion.diagram.svg)

A finite cursor yields an element while available, and once exhausted returns None on every subsequent pull. The model does not define concurrent source mutation.

### Iterable source versus stateful cursor

![Iterable source versus stateful cursor](diagrams/universe-iteration-contracts.diagram.svg)

The Universe Iterate and Iter traits define separate source and pull capabilities. Their associated Item types must agree; selecting a member opens the corresponding source line.

## Implementation reading

Read the [source module](../../../../../../../packages/universe/src/iteration/take.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from packages/universe/src/iteration/take.telos (line 4). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
class TakeIter<I> {
  mut _upstream: I
  mut _remaining: Int
  mut _done: Bool


  init Self(_ upstream: I, _ n)
    where I |= Iter
  {
    if (not Number.hasInstance(n)) or n < 0 or n % 1 != 0 {
      throw ArgumentError("take: n must be a non-negative integer")
    }
    _upstream = upstream
    _remaining = n
    _done = false
  }
```

## Demonstration and verification obligations

Expected behavior to establish: After the first None, repeated next calls return None without polling a producer.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

A base class is a proposed factoring, not a current Universe API. Avoid hidden mutable aliasing or conflating errors with exhaustion.

## Alternatives and trade-offs

Use delegation around a producer if inheritance would constrain cursor representation.

## References

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Full repository source](../../../../../../../packages/universe/src/iteration/take.telos) — locate `class TakeIter`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
