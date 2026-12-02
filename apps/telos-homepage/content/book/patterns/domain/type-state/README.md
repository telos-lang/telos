# Type-State

**Status: substantive head draft; representative source unverified.**

## Central pattern

Represent permitted lifecycle stages in types without claiming linearity.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Phase-indexed operation admission](diagrams/domain-type-state-overview.diagram.svg)

The phase contract rejects a wrong-stage operation; it does not consume aliases.

### Phase-indexed order transitions

![Phase-indexed order transitions](diagrams/indexed-order-lifecycle.diagram.svg)

The miniature begins with Order<Pending>, approves to Order<Approved>, then settles to an Int result. The final node is an observation endpoint, not a new Order type. The original Pending value is not consumed linearly.

## Representative design

Make operations admit only the lifecycle phase they actually consume.

Phase marker types index Order; a module-visible constructor and transition function delimit construction. settle requires the approved phase.

### Complete miniature

From [the representative recipe](indexed-lifecycle.md) and its [source](examples/indexed-lifecycle/main.telos).

```telos
data Pending()
data Approved()

data Order<S: Type> module(_ id: Int)

fn begin(_ id: Int) -> Order<Pending> = Order<Pending>(id)
fn approve(_ order: Order<Pending>) -> Order<Approved> = Order<Approved>(order.id)
fn settle(_ order: Order<Approved>) -> Int = order.id

let order = begin(7)
System.print(settle(approve(order)))
```

Expected behavior:

```text
7
```

### Design forces and selection

Typing prevents accidental phase mismatch, not duplicate use of an old value or authorization by itself. Use a runtime gate when multiple aliases share revocable or mutable lifecycle state.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Indexed Lifecycle | PurchaseOrder requisition to approved; reject wrong phase | [indexed-lifecycle.md](indexed-lifecycle.md) |
| Transition Witness | Evidence linking approved input and next phase | [transition-witness.md](transition-witness.md) |
| Stateful Resource Gate | Closed session rejects stale capability dynamically | [stateful-resource-gate.md](stateful-resource-gate.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/procurement.telos](../../../../../../../examples/ecom/src/procurement.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/sums-and-variants.md](../../../../../../../docs/spec/lang/product/sums-and-variants.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: D06.
