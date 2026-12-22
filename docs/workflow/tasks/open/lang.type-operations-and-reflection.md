---
ticket_code: T0232
---

# lang.type-operations-and-reflection — Qualify type operations and reflection across source and artifacts

State: **OPEN**

## Scope and evidence

The typing plan records focused static and runtime intersection work, including source-denied TypeForm coverage. Full algebra, reflection and package qualification remain separate gates.

## Remaining work

- Reconcile C0–C6 with current type authority and the effective specification. Verify union/intersection identity, membership, narrowing and static evaluation without weakening terminal outcomes.
- Complete source-denied artifact, reflection, tooling and package gates and record remaining failures by owner.

## Planning and implementation records

- [Plan workspace](../../plans/language/typing/README.md)
- [Recorded status](../../plans/language/typing/STATUS.md)
- [Local work sequence](../../plans/language/typing/checkpoints/README.md)

## Source and program anchors

- [telos-semantic/src/static_eval/machine.rs](../../../../telos-semantic/src/static_eval/machine.rs)
- [telos-core/src/typing/descriptor_project.rs](../../../../telos-core/src/typing/descriptor_project.rs)

The linked records retain their original verification scope. This registration did not run builds or tests. Local checkpoint IDs continue to identify steps within the plan.
