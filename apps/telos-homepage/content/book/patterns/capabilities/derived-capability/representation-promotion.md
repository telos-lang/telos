# Representation Promotion

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A finite sequential input needs later indexed access.

## Design

Consume the source once into an owned indexed collection; return that collection as a stronger representation with explicit memory and finiteness constraints. This is conversion, not proof that the original cursor is seekable.

## Demonstration contract

A three-item cursor becomes a collection that can read index 1 repeatedly; an infinite source must not be buffered without a bound.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Promotion pays O(n) traversal and storage. Prefer streaming if only one pass is required.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Repository reference](../../../../../../../packages/universe/src/iteration/iterate.telos); locate `toList ->` (line 364).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
