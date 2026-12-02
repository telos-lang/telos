# Optional Operation

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

An integration can optionally support a fast lookup, but ordinary lookup must always work.

## Design

Represent the optional route separately from required coverage. Check availability with the authoritative resolution/acquisition mechanism before invocation and provide a defined fallback path.

## Demonstration contract

A provider with the route uses fast lookup; a provider lacking it follows ordinary lookup. Do not treat a terminal invocation error as absence.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Optional means availability is not guaranteed. If the operation is indispensable, make it required instead.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/surfaces.md)
- [Related source or design material](../../../../../../../examples/ecom/src/dispatch_pricing.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
