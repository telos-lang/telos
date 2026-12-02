# Conjunctive Capabilities

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A copy-and-replace operation must read and write through the same provider.

## Design

Require both Read and Write evidence on one type parameter, and relate their associated item/key types when the two contracts use different owners. The consumer calls each under its own evidence.

## Demonstration contract

A read-write store satisfies both constraints; a read-only store fails the write obligation.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

Conjunction is not a union of providers or an authorization grant. Split read and write providers when ownership differs.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/associated-types.md)
- [Related source or design material](../../../../../../../examples/ecom/src/capability_workflow.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
