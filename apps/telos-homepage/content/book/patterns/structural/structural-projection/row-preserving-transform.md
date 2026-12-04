# Row-Preserving Transform

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Attach an audit marker to arbitrary records without losing fields unknown to the transformer.

## Design

Capture the open row in a type-level parameter, state the absence of the new key where needed, and form the output row by adding the audit field. Do not reduce the return to a fixed two-field record.

### Named coordinate projection

![Named coordinate projection](diagrams/record-coordinate-projection.diagram.svg)

A consumer requires order and total. The left side shows the flat InvoiceFields alias from the Ecom source; the right side is an illustrative required view. The arrows show matching coordinates; they do not establish width subtyping.

### Record view preserves named coordinates

![Record view preserves named coordinates](diagrams/record-view-lanes.diagram.svg)

Illustrative consumer view selects required named fields; additional fields may exist in the source. Width admission is controlled by the row contract, not by this drawing.

## Demonstration contract

An input containing customer and total retains both fields after stamping. Existing audit key collision must follow explicit rejection or replacement semantics.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Width-admitting inputs and row-preserving outputs are different promises. Use a wrapper record if row extension cannot be proven.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/tuple-and-record-typing.md)
- [Related source or design material](../../../../../../../examples/ecom/src/product_shapes.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
