# Flat Map

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Concatenate nested traversals lazily without collecting every inner result.

## Design

Map each outer item to an Iterate source. The adapter retains the active inner cursor; when it exhausts, pull the next outer item and create its inner cursor. Empty inner sources contribute no items.

## Demonstration contract

Outer values corresponding to [1,2], [], [3] yield 1,2,3 in order and then sticky exhaustion.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A flat map may consume many outer items before yielding one result, and an infinite inner traversal may starve later outer items.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Repository reference](../../../../../../../packages/universe/src/iteration/iter.telos); locate `flatMap<S>` (line 46).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
