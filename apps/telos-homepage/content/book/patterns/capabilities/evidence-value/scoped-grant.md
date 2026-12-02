# Scoped Grant

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A buyer's approval token should apply only to orders in the buyer's organizational scope.

## Design

Permission<P> statically distinguishes the permission kind and stores runtime scope and principal. The consuming approval function compares the order's scope with that stored grant before constructing approved progress.

## Demonstration contract

Matching permission kind and scope admits approval. Same kind with a different scope yields None; wrong permission kind is rejected statically.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Static evidence is not sufficient for resource authorization. Bind scope, expiry and audience as required by the application.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/product/construction.md)
- [Repository reference](../../../../../../../examples/ecom/src/procurement.telos); locate `export fn approve` (line 79).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
