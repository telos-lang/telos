# Visitor Replacement

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Add rendering of expression variants without embedding each rendering operation inside every variant.

## Design

Define a separate rendering operation with one coherent route per admitted variant or variant pair. Keep the domain's closed representation separate from the independently extensible operation.

## Demonstration contract

Literal and Add variants select distinct rendering arms; route coverage or an explicit fallback admits the complete input domain.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Typed multimethods can replace double-dispatch visitor plumbing, but coverage and extension coherence remain obligations. Use match for a compact closed interpreter.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/route-sets.md)
- [Related source or design material](../../../../../../../examples/ecom/src/dispatch_pricing.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
