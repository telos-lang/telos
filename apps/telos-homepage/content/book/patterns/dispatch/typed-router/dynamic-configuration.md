# Dynamic Configuration

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Swap a service implementation while keeping the exposed operation contract stable.

## Design

Store a configurable target behind a fixed surface envelope. Validate replacement coverage before publication, and perform each activation against a coherent target selection.

## Demonstration contract

An admissible replacement changes business behavior while preserving allowed selectors and result contract. An incompatible candidate is rejected without disturbing the previous target.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Configuration changes require atomicity and a lifetime policy for in-flight calls; they are not type changes to the consumer's view.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/typed-dispatch.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
