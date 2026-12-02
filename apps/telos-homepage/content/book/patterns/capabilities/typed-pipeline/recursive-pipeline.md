# Recursive Pipeline

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A composed pair of stages should itself be composable as a stage.

## Design

Make Pipeline<A,B> conform to WorkflowStep with Input equal to A's Input and Output equal to B's Output. Carry the intermediate equality into both formation and conformance. This is an extension of the existing wrapper, not a claim that it already conforms.

## Demonstration contract

Three compatible stages can be grouped as (A then B) then C or A then (B then C) and yield equivalent outputs under the same evaluation policy.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Associativity of observable behavior needs a law: effect order, failure handling and evaluation strategy matter.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/generic-constraints.md)
- [Repository reference](../../../../../../../examples/ecom/src/capability_workflow.telos); locate `export data Pipeline` (line 44).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
