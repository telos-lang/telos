# Blanket Adaptation

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

An algorithm consumes an iterable while the caller holds a cursor.

## Design

Keep Iter.Item and Iterate.Cursor/Item related by explicit equality. An adapter that returns the same cursor is single-pass; a genuine source allocates or creates independent cursor state on each request.

## Implementation reading

Read the [source module](../../../../../../../packages/universe/src/iteration/iterate.telos) as part of its owning package, with its actual dependencies. The excerpt or module is an implementation reference, not a dedicated runnable recipe bundle.

The following bounded excerpt is from packages/universe/src/iteration/iterate.telos (line 7). It is **not** a complete standalone program. The linked file supplies the surrounding declarations and imports.

```telos
trait Iterate
  where
    Self::Cursor |= Iter,
    <Self::Cursor as Iter>::Item == Self::Item
{
  type Item
  type Cursor

  /// Creates a cursor for this iterable value.
  ///
  /// @returns A cursor that yields items in iteration order.
  iter -> Self::Cursor

  /// Creates an iterator that pairs each item with its zero-based index.
  ///
  /// @returns An indexed cursor over this iterable.
```

## Demonstration and verification obligations

Expected behavior to establish: For a fresh source, two cursors begin at the first item independently. For a self-returning cursor, a second traversal may see exhaustion.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Conformance does not imply replayability. Never promise fresh independent traversal for a cursor that returns itself.

## Alternatives and trade-offs

Use an explicit factory-backed source when callers must traverse repeatedly.

## References

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Full repository source](../../../../../../../packages/universe/src/iteration/iterate.telos) — locate `trait Iterate`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
