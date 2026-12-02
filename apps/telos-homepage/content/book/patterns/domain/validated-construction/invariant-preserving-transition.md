# Invariant-Preserving Transition

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Make each domain transition produce a new valid value or an explicit unavailable outcome, without changing the previous snapshot.

## Scenario

A warehouse holds ten pieces. Reserve four, then ship four. An over-reservation must fail without changing either previous snapshot.

## Design

Encapsulate onHand and reserved in a privately constructed product. Check preconditions before building each new balance; derive available from existing components.

## Structure at a glance

![StockBalance ordered components and transition API](diagrams/stock-balance.diagram.svg)

The two components are the entire structural state of the miniature. The factory and transition methods return possible new values.

## Complete source

File: [main.telos](examples/invariant-preserving-transition/main.telos). This standalone loose-source example uses only Universe; no external package dependencies.

```telos
data StockBalance private(
  _ onHand: Int,
  _ reserved: Int,
)

impl StockBalance {
  Self.open(_ quantity: Int) -> Option<StockBalance> {
    if quantity < 0 { return None }
    Some(StockBalance(quantity, 0))
  }

  available -> Int = onHand - reserved

  reserve(_ quantity: Int) -> Option<StockBalance> {
    if quantity <= 0 or quantity > available {
      return None
    }

    Some(StockBalance(onHand, reserved + quantity))
  }

  ship(_ quantity: Int) -> Option<StockBalance> {
    if quantity <= 0 or quantity > reserved {
      return None
    }

    Some(StockBalance(onHand - quantity, reserved - quantity))
  }
}

fn describe(_ balance: StockBalance) -> String {
  "\(balance.onHand)/\(balance.reserved)/\(balance.available)"
}

match StockBalance.open(10) {
  None => System.print("unexpected open failure")
  Some(initial) => {
    System.print(describe(initial))

    match initial.reserve(4) {
      None => System.print("unexpected reserve failure")
      Some(reserved) => {
        System.print(describe(reserved))

        match reserved.ship(4) {
          None => System.print("unexpected ship failure")
          Some(shipped) => {
            System.print(describe(shipped))
            match shipped.reserve(7) {
              None => System.print("over-reservation rejected")
              Some(_) => System.print("unexpected reservation")
            }
            System.print(describe(initial))
            System.print(describe(reserved))
          }
        }
      }
    }
  }
}
```

## Breakdown

### 1. Establish the invariant

open admits only nonnegative quantities and initializes reserved to zero. The intended invariant is 0 <= reserved <= onHand.

### 2. Check each transition

reserve requires a positive quantity no greater than available; ship requires a positive quantity no greater than reserved. Each creates a fresh value with the adjusted fields.

### 3. Observe unchanged history

The demonstration prints the initial and reserved snapshots again after shipping. Their structural bindings remain unchanged.

### 4. Separate failure from mutation

The attempted reservation of seven against six available returns None. The caller can retain the shipped value rather than trying to roll back a partially mutated object.

## Demonstration

From the repository root, using a compatible locally built developer interpreter:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/validated-construction/examples/invariant-preserving-transition/main.telos
```

Expected standard output (not an execution receipt):

```text
10/0/10
10/4/6
6/0/6
over-reservation rejected
10/0/10
10/4/6
```

## Negative or failure case

The over-reservation is a valid program whose domain result must be None. The existing external fixture separately checks private constructor access.

Existing negative source: [examples/ecom/verification/negative/private-constructor.telos](../../../../../../../examples/ecom/verification/negative/private-constructor.telos). Run through its owning ecom harness, not as part of this loose-source demonstration.

## Guarantees and responsibilities

The argument assumes valid initial state and arithmetic behavior. A full inventory model needs unit types, resource IDs, additional operations, persistence and concurrency control. The example is not an atomic database transaction.

## Alternatives and trade-offs

An identity-bearing resource can own a current balance and serialize transitions. Keep the transition logic value-oriented even when the resource must mutate.

## Verification and references

Source-backed adaptation of [examples/ecom/src/inventory.telos](../../../../../../../examples/ecom/src/inventory.telos). The standalone example is newly authored, not a verbatim excerpt.

See [head chapter](README.md) and [example registry](../../../verification/examples.json).

- [product/model.md](../../../../../../../docs/spec/lang/product/model.md)
- [product/construction.md](../../../../../../../docs/spec/lang/product/construction.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
