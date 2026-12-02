# Stateful Resource Gate

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A closed session may still have aliases held by callbacks or other components.

## Design

Share a mutable admission cell owned by the session coordinator. Each capability checks it before interacting with the resource; closing changes the shared cell and releases the resource. The phase of a value cannot invalidate other references automatically.

### Shared resource admission gate

![Shared resource admission gate](diagrams/shared-admission-cell.diagram.svg)

A retained alias consults shared state before every operation. Close is modeled as one-way; the closed-state self-loop means rejected future calls, not a reopened resource.

## Demonstration contract

A retained capability succeeds before close, then rejects afterward. Confirm no underlying operation is performed on the rejected invocation.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Use type-state for locally visible lifecycle transitions and revocation for aliases. Define close-versus-in-flight ordering separately.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Repository reference](../../../../../../../packages/weave/src/intercept/gate.telos); locate `class Revoker` (line 12).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
