# Restricted Family

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Share one permitted activation fragment of a broad callable family.

## Design

Acquire or restrict the family according to the certified selector and route fragment; pass only the restricted value. Preserve admitted argument/result relations and reject omitted activations through all paths.

### Owner, delegated surface and admission boundary

![Owner, delegated surface and admission boundary](diagrams/restricted-authority-boundaries.diagram.svg)

Illustrative separation of owner authority, a restricted read-only grant and a dynamic admission gate. A retained reference is not automatically confined by static typing; returned values may carry authority of their own.

## Demonstration contract

Admitted sends select their correct result; omitted selector or route cannot be reacquired through a cast or reflection.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

A restricted family is behavioral authority, not partial application. Keep receiver access and broader family acquisition with the owner.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/authority.md)
- [Related source or design material](../../../../../../../docs/spec/lang/dispatch/capabilities.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
