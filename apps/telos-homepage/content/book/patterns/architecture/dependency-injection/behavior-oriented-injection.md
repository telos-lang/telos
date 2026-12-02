# Behavior-Oriented Injection

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Pass one necessary operation to a consumer instead of an entire service object.

## Design

Acquire a typed bound family or an ordinary callable representing the required operation and inject that value. Preserve selector labels and the result contract; keep any broader service authority with the coordinator.

## Demonstration contract

A quote consumer invokes the injected pricing operation; an alternative compatible implementation can be supplied for tests.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A bound family retains live receiver behavior. It is not a snapshot or necessarily a confined fragment unless acquisition and authority rules establish that.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/objects/traits.md)
- [Repository reference](../../../../../../../examples/ecom/src/dispatch_pricing.telos); locate `fn callableRoutesAgreeWithDirectMultiDispatch` (line 78).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
