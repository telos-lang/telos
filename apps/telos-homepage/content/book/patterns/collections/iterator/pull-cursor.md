# Pull Cursor

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Adapt a producer callback into a sequential cursor without exposing traversal internals.

## Design

Own a typed next-producing callable and a terminal flag. On each pull, return the produced Option; after the first None, set the flag and stop calling the producer. This is the proposed constructor pattern rather than a claim of an existing Iter.fromNext API.

### Cursor exhaustion is sticky

![Cursor exhaustion is sticky](diagrams/sticky-exhaustion.diagram.svg)

A finite cursor yields an element while available, and once exhausted returns None on every subsequent pull. The model does not define concurrent source mutation.

## Demonstration contract

A producer yielding 4 then None is called exactly twice even if next is observed again; the third cursor observation returns None without polling.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A pull callback may own mutable state and external effects. Distinguish a single cursor from a factory that creates fresh callbacks.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Repository reference](../../../../../../../packages/universe/src/iteration/iter.telos); locate `trait Iter` (line 13).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
