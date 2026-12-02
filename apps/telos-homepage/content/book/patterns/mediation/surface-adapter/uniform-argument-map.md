# Uniform Argument Map

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Adapt every admitted call argument through one coherent transformation, such as decoding an encoded argument.

## Design

Define the transformation over each admitted parameter lane, preserving selector kind, labels, arity and result relations as required by the transformer specification. State how rest parameters and repeated types are handled.

## Demonstration contract

A correctly encoded argument decodes to the original admitted input; a malformed input fails under the declared boundary. Distinguishable original routes must remain distinguishable or be coherently resolved.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Unlike a transparent interceptor, an argument map changes the exposed contract. Prefer a domain adapter for a handful of methods.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/transformers.md)
- [Repository reference](../../../../../../../docs/spec/lang/dispatch/transformers.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
