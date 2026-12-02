# Exact-Value Route

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Treat a small exact value as a special route while retaining a general recurrence or operation.

## Design

Use the authoritative exact-value type form in a route signature and provide a general fallback. Check exact-value formation and overlap/coherence before publishing executable syntax.

## Demonstration contract

The special value reaches the exact route and other admitted values reach the general route. Ambiguous intersecting routes must not depend on declaration order.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

An exact-value route is not an arbitrary guard predicate. For a local recurrence, ordinary branching may be clearer.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/route-sets.md)
- [Repository reference](../../../../../../../examples/ecom/src/historical_pricing.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
