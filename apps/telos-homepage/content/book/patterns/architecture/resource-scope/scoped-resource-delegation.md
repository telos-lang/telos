# Scoped Resource Delegation

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Allow a handler to read a resource during one operation without giving it unrestricted file or network authority.

## Design

Issue a narrow resource capability coupled to explicit scope and lifetime state. Restrict permitted actions and paths/identities at the trusted boundary; revoke or close it when the operation ends.

### Resource transaction lifecycle

![Resource transaction lifecycle](diagrams/transaction-lifecycle.diagram.svg)

Illustrative resource protocol, not an implementation of a Telos transaction API. Commit and rollback finish the transaction; the coordinator must define exceptions, cancellation and cleanup.

## Demonstration contract

The handler reads the admitted resource during its lease. A different resource or a call after release is rejected before the underlying effect.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

A scoped grant is not a global sandbox. Validate all delegated return paths and define concurrency/close semantics.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/capabilities.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
