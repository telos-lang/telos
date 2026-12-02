# Callable Value Strategy

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A named policy must carry configuration and remain independently invocable.

## Design

Define a domain policy value with the appropriate callable behavior and precise parameter labels/result. Keep state/configuration in its declared components; pass the typed callable to the consumer.

## Demonstration contract

Two configured strategies yield different valid prices for identical inputs; an incompatible call shape is rejected.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

A named callable is useful for identity and configuration. Prefer a closure for short-lived local behavior.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/callables/callable-values.md)
- [Related source or design material](../../../../../../../examples/ecom/src/dispatch_pricing.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
