# Capability Taxonomy

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

An amount may support multiplication without supporting ordering or arbitrary reversed multiplication.

## Design

Keep Mul<R> and RMul<L> distinct with associated output types; constrain only the capability used by the consumer. A numeric family is not a monolithic interface requiring all operators.

## Demonstration contract

A tariff multiplied by a compatible mass yields the associated charge; unrelated ordering or reflected operations are not inferred merely from Mul evidence.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Use the smallest algebraic capability set needed. Mathematical associativity or commutativity requires explicit laws.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/objects/traits.md)
- [Repository reference](../../../../../../../examples/ecom/src/commercial_units.telos); locate `export const fn tariffProduct` (line 96).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
