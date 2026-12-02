# Failure Normalization

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Translate provider-specific failures into stable application outcomes at the integration boundary.

## Design

Match the provider's declared failure categories and map each to a meaningful domain error. Retain opaque diagnostic context privately where needed; unexpected infrastructure failures must not be disguised as expected business denial.

## Demonstration contract

A provider decline becomes a domain decline; a transient transport failure follows a distinct retry/unavailable policy.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Normalization intentionally loses provider-specific detail. Do not collapse failures that require different remediation, and do not expose sensitive raw messages.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/diagnostic/result.md)
- [Repository reference](../../../../../../../examples/ecom/src/workflows.telos); locate `export data CheckoutFailure` (line 21).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
