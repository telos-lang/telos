# Contract Violation

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Distinguish programmer misuse of an operation from a recoverable domain outcome.

## Design

Document the precondition at the operation boundary. Use an appropriate argument/contract diagnostic for violations of the API contract; use Option, Result or a domain sum for expected alternative outcomes.

## Demonstration contract

A valid call succeeds; an invalid argument violates the documented boundary, while an ordinary domain rejection follows the domain failure contract.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Do not use exceptions as a catch-all for expected business outcomes. Consult the current diagnostic migration status before choosing exact error APIs.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/diagnostic/README.md)
- [Repository reference](../../../../../../../docs/spec/lang/diagnostic/argument-and-contract-errors.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
