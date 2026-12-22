---
ticket_code: T0230
---

# lang.dispatch-and-reflection — Complete typed dispatch and reflection migration

State: **OPEN**

## Scope and evidence

Typed dispatch, checked acquisition, descriptive reflection and their artifact boundaries are partly implemented. The dispatch status and receipts record the implemented slices.

## Remaining work

- Reconcile C1–C7 against the live compiler, runtime and Universe contracts. Preserve exact selector, receiver, access and dispatch-world authority.
- Complete the remaining C8 migration and source, runtime, artifact and tooling certification. Record focused and broad evidence separately.

## Planning and implementation records

- [Plan workspace](../../plans/language/dispatch/README.md)
- [Recorded status](../../plans/language/dispatch/STATUS.md)
- [Local work sequence](../../plans/language/dispatch/checkpoints/patch-ledger.md)

## Source and program anchors

- [telos-semantic/src/checker/call.rs](../../../../telos-semantic/src/checker/call.rs)
- [telos-core/src/vm/dispatch_world.rs](../../../../telos-core/src/vm/dispatch_world.rs)

The linked records retain their original verification scope. This registration did not run builds or tests. Local checkpoint IDs continue to identify steps within the plan.
