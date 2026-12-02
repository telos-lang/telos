# Resource Scope

**Status: substantive design head; standalone representative implementation pending.**

## Central pattern

Separate lifecycle ownership from delegated resource operations.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Resource admission by lifetime](diagrams/architecture-resource-scope-overview.diagram.svg)

Closing rejects future operations; it need not cancel previously admitted calls.

### Resource transaction lifecycle

![Resource transaction lifecycle](diagrams/transaction-lifecycle.diagram.svg)

Illustrative resource protocol, not an implementation of a Telos transaction API. Commit and rollback finish the transaction; the coordinator must define exceptions, cancellation and cleanup.

## Representative design

Reject operation activation after a resource or lease has been closed.

The coordinator owns resource creation and release; delegates a narrow capability coupled to shared state. Revoker/Gate illustrates a dynamic admission check that remains meaningful even if a reference escapes.

## Guarantees and trade-offs

No automatic linear lifetime proof is claimed. Concurrent in-flight operations need a separate close/drain/cancel policy. Use a lexical callback scope to reduce exposure, and a shared gate where escaped references remain possible.

## Representative walkthrough

Read [Use-After-Close Gate](use-after-close-gate.md) for the source-oriented design and expected demonstration. An operation before closure is admitted; an escaped handle used afterward is rejected. This is not an execution receipt.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Transaction Executor | Coordinator retains commit and rollback | [transaction-executor.md](transaction-executor.md) |
| Scoped Resource Delegation | Network/file capability limited to operation | [scoped-resource-delegation.md](scoped-resource-delegation.md) |
| Use-After-Close Gate | Detect escaped stale authority; no automatic lifetime proof | [use-after-close-gate.md](use-after-close-gate.md) |

## Source and verification notes

- Source seed: [packages/http](../../../../../../../packages/http). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/capabilities.md](../../../../../../../docs/spec/lang/dispatch/capabilities.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: CAP28.
