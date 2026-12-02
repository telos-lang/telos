# Transactional Outbox

**Status: specification-level design draft; standalone demonstration pending.**

## Intent and scenario

Commit domain state and the intention to publish an event without losing messages across a process failure.

## Design

Compute state change and event intent in the functional core. In one durable storage transaction persist the new state plus an outbox row; a separate dispatcher retries publication and marks progress under an idempotency policy.

## Demonstration contract

If the transaction fails, neither change survives. If the process stops after commit but before publication, the pending outbox row is recoverable.

This is a specification-level design. The scenario describes the intended contract without introducing an unverified API or claiming a working implementation.

## Guarantees, obligations and alternatives

An outbox provides recoverable intent, not exactly-once delivery. Consumers and dispatchers need deduplication and ordering policy; no storage implementation is asserted.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/objects/values.md)
- [Related source or design material](../../../../../../../examples/ecom/src/workflows.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
