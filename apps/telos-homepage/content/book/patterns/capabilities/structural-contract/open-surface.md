# Open Surface

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

A consumer needs a required quote operation while allowing providers to offer additional routes.

## Design

Declare the required selector contract and an open extension tail, as QuoteService does with .... The consumer may invoke only the operations known through its static view unless it obtains further checked evidence.

## Demonstration contract

A provider with the quote operation plus inventory operations satisfies the open contract; a provider without quote coverage does not.

The linked repository material is a concrete reading reference for the mechanism. It is not a dedicated complete source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

An open surface admits extensions; it is not an unconstrained dynamic receiver or a security boundary.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/surfaces.md)
- [Repository reference](../../../../../../../examples/ecom/src/dispatch_pricing.telos); locate `protocol QuoteService` (line 51).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
