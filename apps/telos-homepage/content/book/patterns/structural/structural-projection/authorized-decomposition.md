# Authorized Decomposition

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Read the publicly observable coordinates of a product without exposing slot-only state.

## Design

SettlementEnvelope exposes order and amount while retaining _internalReference as semantic state. Use authorized component projection or decomposition, not a getter name guessed from storage.

### Record view preserves named coordinates

![Record view preserves named coordinates](diagrams/record-view-lanes.diagram.svg)

Illustrative consumer view selects required named fields; additional fields may exist in the source. Width admission is controlled by the row contract, not by this drawing.

## Demonstration contract

Public coordinates remain observable; the hidden reference cannot be projected through a getter. Equality can still distinguish values with differing hidden state.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Decomposition is not all-state serialization. Use an explicitly authorized export method when hidden data must cross a boundary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/tuple-and-record-typing.md)
- [Repository reference](../../../../../../../examples/ecom/src/product_shapes.telos); locate `export data SettlementEnvelope` (line 26).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
