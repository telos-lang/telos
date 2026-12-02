# Typed Collector

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Materialize an iterable into a collection whose item domain matches the source.

## Design

Use the Collect capability's associated Item contract and require an Iterate source with the corresponding item type. Let the destination own its accumulation semantics, such as encounter order or key equivalence.

## Demonstration contract

Collecting an iterable of Int into an Int collection succeeds; an incompatible item domain is rejected unless an explicit mapping stage converts it.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Collecting a Map or Set is not equivalent to collecting a List: duplicates and ordering follow the destination contract.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/collection-capabilities.md)
- [Repository reference](../../../../../../../packages/universe/src/traits.telos); locate `export trait Collect` (line 140).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
