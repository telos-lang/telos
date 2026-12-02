# Event Reducer

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Make state reconstruction a deterministic function of the previous state and an event.

## Scenario

Credit 8 and debit 3 from an initial balance 0 reconstructs balance 5.

## Design and breakdown

AccountEvent describes facts; apply produces an updated balance without mutating history.

![Replay folds events into state](diagrams/architecture-event-sourcing-overview.diagram.svg)

## Complete source

File: [main.telos](examples/event-reducer/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data AccountEvent {
  Credited(_ amount: Int)
  Debited(_ amount: Int)
}

fn apply(_ balance: Int, event: AccountEvent) -> Int {
  match event {
    Credited(amount) => balance + amount
    Debited(amount) => balance - amount
  }
}

let opened = 0
let credited = apply(opened, event: Credited(8))
let finalBalance = apply(credited, event: Debited(3))
System.print(finalBalance)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/architecture/event-sourcing/examples/event-reducer/main.telos
```

Expected output (not observed execution):

```text
5
```

## Guarantees and obligations

Replay assumes an ordered valid stream and deterministic arithmetic. The reducer does not enforce durable ordering or exactly-once persistence.

## Alternatives and trade-offs

Use direct state updates if replay, audit or historical reconstruction are not requirements.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/events.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
