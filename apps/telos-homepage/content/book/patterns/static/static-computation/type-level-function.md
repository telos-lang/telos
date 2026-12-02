# Type-Level Function

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Compute a type-level result from an admitted pack or type constructor instead of repeating a family of hand-written aliases.

## Design

Declare a type function over the correct type-level domain; distinguish a pack sequence from a proper type and an ordinary runtime value. Establish totality or a well-defined formation restriction for the supported input set.

## Demonstration contract

An empty and a three-element pack form distinct computed arities or shapes as specified; wrong-kind input is rejected during formation.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Type computation does not imply arbitrary runtime evaluation. Use a simple generic alias when no structural computation is needed.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/typing/static-evaluation.md)
- [Repository reference](../../../../../../../docs/spec/lang/typing/type-level-domains.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
