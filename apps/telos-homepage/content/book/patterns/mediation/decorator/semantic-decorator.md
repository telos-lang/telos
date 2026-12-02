# Semantic Decorator

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Wrap a payment capture operation with domain-specific policy while retaining meaningful domain outcomes.

## Design

Define a wrapper exposing the same explicit capture contract and owning a delegate. Validate the policy before forwarding; return an admitted denial or original result instead of a raw arbitrary replacement.

## Demonstration contract

An allowed capture delegates once; a denied capture returns the defined failure and never charges the underlying provider.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

This is domain-aware composition, not generic interception. Use Intercept<S> when the policy is selector-independent and can preserve Arm::Result.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
