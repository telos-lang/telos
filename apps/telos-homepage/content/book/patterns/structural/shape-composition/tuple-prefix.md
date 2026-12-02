# Tuple Prefix

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Extend an ordered coordinate layout from XY to XYZ while retaining the original coordinate order.

## Design

Define the XY shape with two positions, expand its positional lane with * into the extended shape, then append the Z coordinate. Keep labeled contributions in the labeled lane; complete *** replay is distinct from positional expansion.

### Tuple prefix and positional expansion

![Tuple prefix and positional expansion](diagrams/tuple-prefix-lanes.diagram.svg)

Illustrative ordered shape construction: a fixed prefix is followed by the remaining positional coordinates. Keyed coordinates are not implicitly converted into positions.

## Demonstration contract

The derived shape has three positional coordinates with the original first two unchanged. Reject an expansion that tries to inject a keyed unordered shape.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Shape reuse does not create nominal subtyping. Prefer a nested XY value when XY is independently meaningful.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/composition.md)
- [Related source or design material](../../../../../../../examples/ecom/src/product_shapes.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
