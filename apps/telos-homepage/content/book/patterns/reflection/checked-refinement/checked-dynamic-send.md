# Checked Dynamic Send

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Invoke a dynamically selected operation while preventing its arbitrary result from escaping as a precise type.

## Design

Resolve the selected receiver/selector/argument pack and check the required result contract. Distinguish resolution miss from an exception thrown by an admitted target. Never reinterpret a terminal failure as a retryable miss automatically.

## Demonstration contract

A compatible send returns its certified result. An incompatible result or missing route produces the appropriate boundary failure.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Use a typed family or ordinary call whenever selection is statically known. Dynamic checking does not remove the need for authority checks.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-tests.md)
- [Repository reference](../../../../../../../packages/weave/src/dispatch/reflective.telos); locate `class Send` (line 21).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
