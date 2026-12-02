# Validated Construction

**Status: substantive head draft; representative source parsed; semantic and runtime verification pending.**

## Intent and motivation

A validated value should represent a stable invariant established by its authorized construction paths. Transition operations preserve that invariant by constructing new values only after checking their preconditions.

## General design

Restrict creation and preserve domain invariants.

## Structure at a glance

![StockBalance: two structural fields, computed availability, checked construction and transitions](diagrams/stock-balance.diagram.svg)

The diagram uses the invariant-preserving transition miniature, not the PositiveQuantity smart-constructor example below. Only onHand and reserved are structural state; available is derived behavior.

## Complete representative example

File: [main.telos](examples/smart-constructor/main.telos). Shared with the [Smart Constructor](smart-constructor.md) recipe.

```telos
data PositiveQuantity private(_ units: Int)

impl PositiveQuantity {
  Self.of(_ units: Int) -> Option<PositiveQuantity> {
    if units <= 0 {
      return None
    }

    Some(PositiveQuantity(units))
  }
}

fn describe(_ quantity: Option<PositiveQuantity>) -> String {
  match quantity {
    Some(value) => "accepted: \(value.units)"
    None => "rejected"
  }
}

System.print(describe(PositiveQuantity.of(4)))
System.print(describe(PositiveQuantity.of(0)))
System.print(describe(PositiveQuantity.of(-1)))
```

## Walkthrough

**Restrict construction.** The private constructor is callable from the authorized implementation, not generally available to an outside consumer.

**Check before producing evidence.** of checks the raw input and returns None on invalid quantities. A successful result contains an actual PositiveQuantity, not a Boolean beside unvalidated input.

**Consume the fact.** describe matches Option. Other consumers can require PositiveQuantity directly and avoid rechecking the same stable invariant.

## Demonstration

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/validated-construction/examples/smart-constructor/main.telos
```

Expected output:

```text
accepted: 4
rejected
rejected
```

## Pattern selection

Use a smart constructor for initial facts, an invariant-preserving transition for evolving snapshots, and a validated boundary value when several consumers depend on the same fact.

## Guarantees and limits

- Private construction is not authentication or a proof of arbitrary semantic laws.
- Dynamic resource state, arithmetic limits and concurrency require additional checks.

The individual recipes develop these alternatives with their own complete source and relevant negative checks.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Smart Constructor | StockBalance.open; reject negative stock and private construction | [smart-constructor.md](smart-constructor.md) |
| Invariant-Preserving Transition | Reserve, ship, release; verify balance law | [invariant-preserving-transition.md](invariant-preserving-transition.md) |
| Validated Boundary Value | ValidateAmount; raw versus validated amount | [validated-boundary-value.md](validated-boundary-value.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/inventory.telos](../../../../../../../examples/ecom/src/inventory.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/construction.md](../../../../../../../docs/spec/lang/product/construction.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [domain/validated-construction.md](../validated-construction.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: D03.
