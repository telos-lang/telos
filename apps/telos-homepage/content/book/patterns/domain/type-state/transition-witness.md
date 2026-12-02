# Transition Witness

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A purchasing workflow must preserve evidence of who approved a requisition as it moves to the approved phase.

## Design

Use an indexed progress sum whose Approved case owns the approver, and an approval function consuming a requisition plus permission. Return the new PurchaseOrder<ApprovedPhase>; retain the same order identity and terms. The witness belongs to that transition, not an unrelated Boolean.

### Phase-indexed order transitions

![Phase-indexed order transitions](diagrams/indexed-order-lifecycle.diagram.svg)

The miniature begins with Order<Pending>, approves to Order<Approved>, then settles to an Int result. The final node is an observation endpoint, not a new Order type. The original Pending value is not consumed linearly.

## Demonstration contract

A valid scoped approver produces the approved phase with principal retained. Wrong permission kind is a typing rejection; wrong organizational scope is a runtime rejection.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Unlike a state flag, the phase restricts later operations. It does not prove uniqueness of a transition or freshness; add an idempotency/revision policy.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Repository reference](../../../../../../../examples/ecom/src/procurement.telos); locate `export fn approve` (line 79).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
