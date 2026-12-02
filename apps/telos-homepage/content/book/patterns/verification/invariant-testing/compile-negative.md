# Compile-Negative

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Test that invalid programs fail for the intended static reason, not merely that the compiler exits nonzero.

## Design

Maintain one minimal isolated rejected source alongside a positive control. Invoke semantic checking, capture the diagnostic category, and require the expected domain/type failure. Parser failure or Universe bootstrap failure is inconclusive.

## Demonstration contract

The nominal identifier mismatch parses but fails semantic checking for incompatible identity domains; its valid counterpart succeeds.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

A negative fixture must not depend on an unrelated error. Record toolchain identity and source digest alongside the diagnostic.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Repository reference](../../../../../../../examples/ecom/verification/negative/nominal-id.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
