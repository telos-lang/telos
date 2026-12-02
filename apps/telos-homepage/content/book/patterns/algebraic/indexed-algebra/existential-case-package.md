# Existential Case Package

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A heterogeneous predicate tree must compare field values of the same unknown type without erasure.

## Design

The Equal<T> case packages two OrderExpr<T> operands and a case-local Eq constraint. Matching the case opens the hidden T and restores both shared type identity and evidence. LessThan requires PartialOrd instead.

## Demonstration contract

Comparing money with money succeeds; attempting to compare money with a customer identifier does not form the case. The predicate evaluator can compare without a cast.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Existential packaging is useful when a collection stores different hidden types with the same consumer-facing operation. It does not make those hidden types interchangeable.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Repository reference](../../../../../../../examples/ecom/src/query.telos); locate `Equal<T: Type>(` (line 119).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
