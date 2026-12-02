# Proof-Refining Specialization

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Choose a specialized implementation only after a static proposition establishes its required evidence.

## Design

Use a compiler-recognized proof condition, such as conformance or type equivalence, in the admitted static branch. The specialized body must receive the refined proof environment; an ordinary Boolean predicate is insufficient.

## Demonstration contract

When the proposition proves the needed evidence, the specialized branch can use it. Without proof, the general branch remains well formed.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Proof-refining conditions are not ordinary dynamic checks. The implementation coverage must be verified against the accepted type-test and static-evaluation contracts.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/static-evaluation.md)
- [Repository reference](../../../../../../../docs/spec/lang/typing/type-tests.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
