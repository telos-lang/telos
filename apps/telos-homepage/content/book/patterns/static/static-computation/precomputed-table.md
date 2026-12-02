# Precomputed Table

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Generate a small deterministic lookup value during static evaluation to avoid repeated runtime computation.

## Design

Define a const-eligible bounded generator and a closed input domain. Store the resulting table in an eligible representation, then compare lookup results with the same calculation performed at runtime.

### Compile-time construction and runtime reuse

![Compile-time construction and runtime reuse](diagrams/payment-terms-evaluation.diagram.svg)

The source defines PaymentTerms with defaults observing earlier components and a const standardTerms value. Runtime observation is depicted conceptually; no static evaluation or execution result is asserted by this figure.

## Demonstration contract

Every precomputed entry agrees with the runtime formula, including endpoints. Excessive or ineligible evaluation fails with an explicit resource/eligibility diagnostic.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Compile-time work trades runtime cost for build cost and artifact size. Do not assume arbitrary mutable containers are const-eligible.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/static-evaluation.md)
- [Repository reference](../../../../../../../docs/spec/lang/typing/static-evaluation.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
