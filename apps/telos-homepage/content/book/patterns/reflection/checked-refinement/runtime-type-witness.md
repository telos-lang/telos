# Runtime Type Witness

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Test membership using a runtime-selected semantic type value rather than a fixed type literal.

## Design

Use the compiler-owned type-test operation with a TestOf<B>-compatible target under the accepted runtime target contract. Carry the bound and evidence through checking and lowering; do not replace semantic membership with a raw class-name comparison.

### Membership test branches

![Membership test branches](diagrams/membership-branches.diagram.svg)

The successful branch can read Identifier.value after a fixed-target membership test. The other branch returns a separate description. This models control flow, not a mutable object state.

## Demonstration contract

Matching values refine to the certified target relation; nonmatching values do not. Applied and structural targets must agree with fixed-target membership where admitted.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

The runtime type-value RHS remains an implementation gate in the type-test specification. Do not publish a supposedly runnable alternate .is(target) method.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/type-tests.md)
- [Repository reference](../../../../../../../docs/spec/lang/typing/type-tests.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
