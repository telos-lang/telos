# Capability Refinement

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A seekable sequence should remain usable wherever sequential traversal is required.

## Design

Model the refined trait as establishing the base capability and additional operations, with a coherent associated Item. Ensure one derivation route does not create conflicting witnesses.

## Demonstration contract

A seekable provider satisfies a generic sequential consumer; an ordinary cursor does not gain arbitrary seek operations.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Refinement expresses evidence implication; it does not prove the stronger complexity or behavioral laws.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/associated-types.md)
- [Repository reference](../../../../../../../docs/spec/lang/objects/traits.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
