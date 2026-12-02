# Stage-Indexed Failure

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

A checkout pipeline should report whether normalization or policy evaluation failed, retaining each failure domain.

## Design

Define a sum First(F1) or Second(F2) indexed by both stage failure types. Match the first result before running the second, wrapping each failure in the corresponding case.

## Demonstration contract

A failed normalization returns First and never activates policy; a policy failure returns Second after successful normalization.

This is a specification-level design. The example describes the intended relationship without inventing an unverified source API or claiming a working implementation.

## Guarantees, obligations and alternatives

This keeps provenance but can grow nested error structures. Map into a shared domain failure only where loss of stage identity is intentional.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/generic-constraints.md)
- [Related source or design material](../../../../../../../examples/ecom/src/capability_workflow.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
