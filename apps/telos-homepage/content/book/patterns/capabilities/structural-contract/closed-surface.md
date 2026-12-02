# Closed Surface

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A published plugin contract must prevent accidental extension of its declared application surface.

## Design

Use a closed surface envelope and compare its selected extension shape according to the normative surface rules. Distinguish the required base behavior from extensions; do not assume closed means no universal/root behavior.

## Demonstration contract

An implementation with the admitted extension shape is accepted; incompatible extra extension entries fail the closed-surface obligation.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Closedness is structural contract matching, not automatic authority confinement. Prefer an open tail for evolvable integration contracts.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/surfaces.md)
- [Related source or design material](../../../../../../../examples/ecom/src/dispatch_pricing.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
