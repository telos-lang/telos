# Prototype-Like Delegation

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Reuse behavior from an independent object without making it a superclass.

## Design

Forward selected behavior from a contained delegate rather than introducing an ancestry edge. Preserve the actual receiver selected by the forwarding contract, and state which local behavior may override or supplement it.

## Demonstration contract

A forwarded read observes the delegate's current state while the facade retains distinct nominal identity.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

Delegation does not inherit fields, initialization, or exact type identity. Use ordinary composition when forwarding rules are unnecessary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/forwarding.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
