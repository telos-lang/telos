# Nominal Product Expansion

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A location and a delivery coordinate share structural state but should remain distinct nominal values.

## Design

Use an authorized product as a shape source and expand its composable coordinates into a separate product. The destination owns its new components. The source's methods and nominal identity are not copied automatically.

### Record expansion with member-level mapping

![Record expansion with member-level mapping](diagrams/invoice-coordinate-expansion.diagram.svg)

The actual InvoiceFields declaration expands DocumentIdentity and DocumentDates, then adds total. Each named coordinate retains its provenance and type.

## Demonstration contract

The destination exposes the inherited shape coordinates plus its new coordinates; a consumer requiring Location does not automatically accept DeliveryCoordinate.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Expansion must respect hidden components and topology. Prefer explicit nesting if retaining the original owner identity matters.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/composition.md)
- [Related source or design material](../../../../../../../examples/ecom/src/product_shapes.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
