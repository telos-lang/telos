# Variant-Specific Route

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Select a specialized pricing route even when the caller sees the closed sum root.

## Design

Declare a general Offering route and Physical/Digital-specific routes for the same selector. Pass an Offering-typed value whose runtime variant is Physical.

### Two-dimensional route resolution

![Two-dimensional route resolution](diagrams/route-resolution-space.diagram.svg)

Explore four argument combinations from the commerce route set. Each authored case displays applicability and the most specific expected implementation. This is not a runtime execution receipt.

## Demonstration contract

The existing pricing fixture expects rule physical and net 1000 from requestQuote; general coverage still admits other cases.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Runtime selection is based on the admitted route set and semantic argument membership; it is not merely overload resolution on the static variable type.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/route-sets.md)
- [Repository reference](../../../../../../../examples/ecom/src/dispatch_pricing.telos); locate `fn dispatchUsesRuntimeVariantThroughRootType` (line 68).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
