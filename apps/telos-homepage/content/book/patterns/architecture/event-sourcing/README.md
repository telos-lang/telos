# Event Sourcing

**Status: substantive head draft; representative source unverified.**

## Central pattern

Represent domain transitions as explicit events and reproducible evolution.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Replay folds events into state](diagrams/architecture-event-sourcing-overview.diagram.svg)

Illustrative account reducer replay; durable ordering and atomic persistence are separate obligations.

## Representative design

Make state reconstruction a deterministic function of the previous state and an event.

AccountEvent describes facts; apply produces an updated balance without mutating history.

### Complete miniature

From [the representative recipe](event-reducer.md) and its [source](examples/event-reducer/main.telos).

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

Expected behavior:

```text
5
```

### Design forces and selection

Replay assumes an ordered valid stream and deterministic arithmetic. The reducer does not enforce durable ordering or exactly-once persistence. Use direct state updates if replay, audit or historical reconstruction are not requirements.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Event Algebra | Closed event sum with case-specific payload | [event-algebra.md](event-algebra.md) |
| Event Reducer | State plus event yields next state | [event-reducer.md](event-reducer.md) |
| Idempotent Command | Deduplicate effects under explicit key and transaction policy | [idempotent-command.md](idempotent-command.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/events.telos](../../../../../../../examples/ecom/src/events.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/sums-and-variants.md](../../../../../../../docs/spec/lang/product/sums-and-variants.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: X02.
