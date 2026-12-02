# Application architecture

Status: proposed chapter programme.

| ID | Chapter | Key design decision |
|---|---|---|
| ARC-01 | Functional core, imperative shell | Explicit domain inputs/results, isolate I/O |
| ARC-02 | Boundary normalization | Decode, validate, authorize, execute, encode |
| ARC-03 | Explicit environment | Capability dependencies instead of ambient services |
| ARC-04 | Persistent state and events | Reducers, revision conflicts, idempotency |
| ARC-05 | Typed service composition | Structural surfaces, generic capabilities, callable delegation |
| ARC-06 | Authority and trust | Separate static evidence, issued permission and actual executable scope |
| ARC-07 | Resource lifecycle | Coordinator vs delegated operations; escape, closure, concurrency |
| ARC-08 | Operational mediation | Ordering of authorization, cache, retry, audit and metrics |
| ARC-09 | Migration and interoperability | Checked boundaries, compatibility, replay and typed adapters |

![Pure decision and effect boundary](../patterns/architecture/functional-core/diagrams/architecture-functional-core-overview.diagram.svg)

Use concrete domain rules and transaction/failure semantics. Do not present sequencing of database writes and event publication as atomic. Do not infer purity or thread safety from nominal types, frozen callables or persistent containers. Link implementation blockers instead of masking them with dynamically typed workarounds.

### Resource transaction lifecycle

![Resource transaction lifecycle](../patterns/architecture/resource-scope/diagrams/transaction-lifecycle.diagram.svg)

Illustrative resource protocol, not an implementation of a Telos transaction API. Commit and rollback finish the transaction; the coordinator must define exceptions, cancellation and cleanup.

