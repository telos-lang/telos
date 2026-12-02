# Indexed Cursor

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Traverse an indexed source while making position and exhaustion explicit.

## Design

ListIter stores cursor state and reads through List's indexed operations. A generic indexed cursor needs a source, a reader, a valid extent and a terminal state.

### Cursor exhaustion is sticky

![Cursor exhaustion is sticky](diagrams/sticky-exhaustion.diagram.svg)

A finite cursor yields an element while available, and once exhausted returns None on every subsequent pull. The model does not define concurrent source mutation.

## Implementation reading

Read the [source module](../../../../../../../packages/universe/src/collection/list.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from packages/universe/src/collection/list.telos (line 305). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
class ListIter<T> {
  mut _values: List<T>
  mut _index: Int
  mut _done: Bool

  init Self(_ values: List<T>) {
    _values = values
    _index = 0
    _done = false
  }

  next -> Option<T> {
    if _done { return None }

    if _index < _values.size {
      let mut value = _values[_index]
```

## Demonstration and verification obligations

Expected behavior to establish: A finite sequence yields each indexed element once, then None repeatedly; no read is attempted beyond the extent.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Mutating the underlying source while traversing needs an explicit invalidation or snapshot policy. Iteration is not random access itself.

## Alternatives and trade-offs

Use a pull cursor for sources without meaningful indices.

## References

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Full repository source](../../../../../../../packages/universe/src/collection/list.telos) — locate `class ListIter`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
