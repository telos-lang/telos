# Smart Constructor

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent a validated domain fact by making ordinary external construction go through a checked factory.

## Scenario

A billing request requires a positive quantity. Zero and negative quantities should be rejected before billing.

## Design

Declare a private product constructor, and expose an associated factory returning Option. Use a getter or projected component only after successful construction.

## Complete source

File: [main.telos](examples/smart-constructor/main.telos). This standalone loose-source example uses only Universe; no external package dependencies.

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

## Breakdown

### 1. Restrict construction

The private constructor is callable from the authorized implementation, not generally available to an outside consumer.

### 2. Check before producing evidence

of checks the raw input and returns None on invalid quantities. A successful result contains an actual PositiveQuantity, not a Boolean beside unvalidated input.

### 3. Consume the fact

describe matches Option. Other consumers can require PositiveQuantity directly and avoid rechecking the same stable invariant.

## Demonstration

From the repository root, using a compatible locally built developer interpreter:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/validated-construction/examples/smart-constructor/main.telos
```

Expected standard output (not an execution receipt):

```text
accepted: 4
rejected
rejected
```

## Negative or failure case

The existing commerce private-constructor fixture is the cross-module negative target. The standalone miniature demonstrates successful issuance and invalid input; it does not independently prove external constructor visibility.

Existing negative source: [examples/ecom/verification/negative/private-constructor.telos](../../../../../../../examples/ecom/verification/negative/private-constructor.telos). Run through its owning ecom harness, not as part of this loose-source demonstration.

## Guarantees and responsibilities

Privacy must hold at all authorized construction paths, including reflection where applicable. A positive quantity may still exceed available inventory. Option loses the reason for rejection; use a typed failure when callers need it.

## Alternatives and trade-offs

For simple local arithmetic where validation is used once, a direct guard may be sufficient. Use a validated boundary value when the invariant is reused across several operations.

## Verification and references

Source-backed adaptation of [examples/ecom/src/inventory.telos](../../../../../../../examples/ecom/src/inventory.telos). The standalone example is newly authored, not a verbatim excerpt.

See [head chapter](README.md) and [example registry](../../../verification/examples.json).

- [product/construction.md](../../../../../../../docs/spec/lang/product/construction.md)
- [reflection/authority.md](../../../../../../../docs/spec/lang/reflection/authority.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
