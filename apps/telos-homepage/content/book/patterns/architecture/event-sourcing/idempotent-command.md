# Idempotent Command

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Avoid duplicate business effects when a client retries the same logical command.

## Design

Bind an idempotency key to the canonical command identity and persist its accepted outcome with the state transition. Distinguish exact replay from a conflicting request that reuses the same key with different inputs.

## Demonstration contract

A repeated identical checkout returns the recorded result without reserving stock or charging again. A conflicting duplicate is rejected.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

An in-memory simulation can demonstrate the law but durable idempotence requires an atomic storage policy and coordination with external providers.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Repository reference](../../../../../../../examples/ecom/src/simulation.telos); locate `fn repeatedCheckoutDoesNotReserveOrChargeAgain` (line 144).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
