# Transaction Executor

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Give a business callback access to transactional operations while retaining commit and rollback in the coordinator.

## Design

The executor acquires the transaction, creates a scoped narrow capability and invokes the callback. It interprets the returned domain outcome, commits or rolls back as appropriate, and closes the grant in every exit path.

### Resource transaction lifecycle

![Resource transaction lifecycle](diagrams/transaction-lifecycle.diagram.svg)

Illustrative resource protocol, not an implementation of a Telos transaction API. Commit and rollback finish the transaction; the coordinator must define exceptions, cancellation and cleanup.

## Demonstration contract

A successful callback commits; a failed callback rolls back; a retained scoped handle cannot issue later operations.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

Callback scope alone does not prevent reference escape in the absence of a lifetime proof. Use a dynamic gate and specify nested transaction behavior.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/capabilities.md)
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
