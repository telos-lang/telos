# Ambiguous Operator

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Avoid accidental priority when both operands contribute competing operator implementations.

## Design

Analyze the direct and reflected candidate route sets together. Add an explicit coherent resolution or remove the overlap rather than relying on declaration order.

## Demonstration contract

A unique admitted pair is selected; conflicting incomparable candidate behavior fails the intended coherence diagnostic.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Operator resolution is a typed dispatch contract, not a fallback chain. Use a named conversion or operation if intent is inherently directional.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/bilateral-operators.md)
- [Repository reference](../../../../../../../docs/spec/lang/dispatch/bilateral-operators.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
