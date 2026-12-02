# Associated-Type-Preserving Decorator

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Measure a decoder without replacing its associated Input, Output or Failure types.

## Design

Parameterize the wrapper by the decoder, project its associated types into the wrapper conformance, and constrain the inner value with the decoder capability. Record timing separately from the original result.

## Demonstration contract

A decoder of String to Order with DecodeFailure remains usable in the same pipeline after wrapping.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Associated-type projection preserves the static relation, not decoder purity or timing precision. A generic behavioral transformer that changes the result is a different pattern.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/interception.md)
- [Repository reference](../../../../../../../examples/ecom/src/capability_workflow.telos); locate `export trait WorkflowStep` (line 7).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
