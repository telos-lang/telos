# Dispatch Strategy

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Choose a pricing strategy from runtime product and channel cases without manually inspecting every combination.

## Design

Provide a coherent route set with general, specialized and overlap cases. Activate through the root-typed domain values; the selected arm implements the decision.

## Demonstration contract

Physical online resolves to its specific strategy; digital online falls back to the channel route.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Dispatch-based strategy selection is constrained by admitted coverage and specificity, not arbitrary first-match ordering.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/callables/callable-values.md)
- [Repository reference](../../../../../../../examples/ecom/src/dispatch_pricing.telos); locate `impl PricingEngine` (line 18).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
