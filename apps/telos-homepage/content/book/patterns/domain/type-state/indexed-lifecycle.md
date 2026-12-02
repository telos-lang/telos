# Indexed Lifecycle

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Make operations admit only the lifecycle phase they actually consume.

## Scenario

A pending order becomes approved; the approved order is eligible for settlement.

## Design and breakdown

Phase marker types index Order; a module-visible constructor and transition function delimit construction. settle requires the approved phase.

![Phase-indexed operation admission](diagrams/domain-type-state-overview.diagram.svg)

### Phase-indexed order transitions

![Phase-indexed order transitions](diagrams/indexed-order-lifecycle.diagram.svg)

The miniature begins with Order<Pending>, approves to Order<Approved>, then settles to an Int result. The final node is an observation endpoint, not a new Order type. The original Pending value is not consumed linearly.

## Complete source

File: [main.telos](examples/indexed-lifecycle/main.telos). Standalone loose-source example; requires the compatible Universe.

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

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/type-state/examples/indexed-lifecycle/main.telos
```

Expected output (not observed execution):

```text
7
```

## Negative fixture

The following separate program must be rejected for the incompatible domain or phase, rather than for an unrelated syntax or bootstrap failure.

File: [reject.telos](examples/indexed-lifecycle/reject.telos).

```telos compile_fail
data Pending()
data Approved()
data Order<S: Type>(_ id: Int)
fn settle(_ order: Order<Approved>) -> Int = order.id
let invalid = settle(Order<Pending>(7))
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/domain/type-state/examples/indexed-lifecycle/reject.telos
```

## Guarantees and obligations

Typing prevents accidental phase mismatch, not duplicate use of an old value or authorization by itself.

## Alternatives and trade-offs

Use a runtime gate when multiple aliases share revocable or mutable lifecycle state.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/procurement.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
