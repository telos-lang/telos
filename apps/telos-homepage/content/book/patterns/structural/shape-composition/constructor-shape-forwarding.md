# Constructor Shape Forwarding

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A class initializer needs to preserve the superclass's constructor labels without duplicating their declarations.

## Design

Obtain the admitted constructor shape from the authoritative owner and replay its appropriate argument lanes at the initialization boundary. Keep local fields, superclass initialization and forwarding order explicit.

### Tuple prefix and positional expansion

![Tuple prefix and positional expansion](diagrams/tuple-prefix-lanes.diagram.svg)

Illustrative ordered shape construction: a fixed prefix is followed by the remaining positional coordinates. Keyed coordinates are not implicitly converted into positions.

## Demonstration contract

Inherited positional and labeled inputs arrive at the super initializer unchanged. A missing or duplicate label is rejected rather than synthesized.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Do not conflate structural product expansion with class ancestry or automatically expose private superclass state.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/composition.md)
- [Related source or design material](../../../../../../../examples/ecom/src/product_shapes.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
