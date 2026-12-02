# Protection Proxy

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Give a report viewer read access without exposing the underlying writer or administrative operations.

## Design

Generate or construct a confined surface containing only the admitted read selectors. Keep the raw receiver and privileged references outside the delegate's reach; preserve authority through dynamic and reflective boundaries.

### Revocable capability state

![Revocable capability state](diagrams/revocable-grant.diagram.svg)

Revocation changes future admission for the delegated grant. The receiver's owner authority remains distinct, and in-flight behavior is outside this model.

## Demonstration contract

Reading succeeds; omitted writes, recovery of raw target and reflective acquisition of omitted routes must be rejected or unavailable.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

A narrower static type is not automatically a security membrane. Validate confinement and returned capabilities as well as visible method names.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/authority.md)
- [Related source or design material](../../../../../../../docs/spec/lang/dispatch/capabilities.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
