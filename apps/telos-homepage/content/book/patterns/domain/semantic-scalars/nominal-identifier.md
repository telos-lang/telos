# Nominal Identifier

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Prevent values from different identity domains being interchanged even when their physical representation is identical.

## Scenario

An order and a customer both have numeric identifier 42. A receipt must carry the order identity, not the customer identity.

## Design

Use separate nominal data types and a typed receipt constructor. Keep conversion to the raw integer at the display boundary.

## Complete source

File: [main.telos](examples/nominal-identifier/main.telos). This standalone loose-source example uses only Universe; no external package dependencies.

```telos
data OrderId(_ value: Int)
data CustomerId(_ value: Int)

data Receipt(_ order: OrderId)

fn receiptFor(_ order: OrderId) -> Receipt {
  Receipt(order)
}

let order = OrderId(42)
let customer = CustomerId(42)
let receipt = receiptFor(order)

System.print("order: \(receipt.order.value)")
System.print("customer: \(customer.value)")
```

## Breakdown

### 1. Declare the vocabulary

OrderId and CustomerId are distinct nominal declarations. Their component value has the same representation, but their nominal types differ.

### 2. Give the consumer a contract

receiptFor accepts OrderId rather than Int. Receipt retains that distinction instead of erasing it back to an integer.

### 3. Extract only at the boundary

The display reads the component value. Display equality of 42 does not make the two identifiers interchangeable.

## Demonstration

From the repository root, using a compatible locally built developer interpreter:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/nominal-identifier/main.telos
```

Expected standard output (not an execution receipt):

```text
order: 42
customer: 42
```

## Negative or failure case

The call supplies CustomerId where OrderId is required. Both contain Int, but their exact nominal types differ.

File: [reject.telos](examples/nominal-identifier/reject.telos). Keep it separate from the positive program.

```telos compile_fail
data OrderId(_ value: Int)
data CustomerId(_ value: Int)

fn receiptFor(_ order: OrderId) -> OrderId {
  order
}

fn reject(_ customer: CustomerId) -> OrderId {
  receiptFor(customer) // ERROR: incompatible identifier domain
}
```

```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/nominal-identifier/reject.telos
```

The intended semantic rejection must be distinguished from unrelated toolchain or parser failure.

## Guarantees and responsibilities

This does not establish entity existence, valid ranges, authorization, or database uniqueness. Public construction accepts any Int. Add a validated factory when those are part of the value's contract.

## Alternatives and trade-offs

Use a single generic indexed identifier when many identifier categories share an identical operation set. Keep separate named types when their invariants or behavior differ.

## Verification and references

Source-backed adaptation of [examples/ecom/src/foundation.telos](../../../../../../../examples/ecom/src/foundation.telos). The standalone example is newly authored, not a verbatim excerpt.

See [head chapter](README.md) and [example registry](../../../verification/examples.json).

- [product/model.md](../../../../../../../docs/spec/lang/product/model.md)
- [typing/generic-constraints.md](../../../../../../../docs/spec/lang/typing/generic-constraints.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
