# Compile-Time Facade

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Expose storage and search behavior through a facade without maintaining hand-written forwarding bodies for every selector.

## Design

Select the target surface fragments and declare the forwarding relationships using the normative forwarding rules. Give explicit local implementations precedence only where the specification admits that resolution. Keep ownership and receiver binding intact.

## Demonstration contract

Calls to storage and search resolve to their intended delegates. A locally implemented status operation resolves locally, and conflicting unresolved forwarded selectors are rejected.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

A facade organizes the API; it is not nominal inheritance or necessarily an authority-confined boundary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/forwarding.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
