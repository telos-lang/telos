# Semantic Scalar

**Status: substantive head draft; representative source parsed; semantic and runtime verification pending.**

## Intent and motivation

Choose nominal data to retain a semantic distinction at every typed boundary. The underlying representation can remain simple, but raw equality of components is not a license to substitute one domain for another.

## General design

Model distinctions independently of representation.

## Complete representative example

File: [main.telos](examples/nominal-identifier/main.telos). Shared with the [Nominal Identifier](nominal-identifier.md) recipe.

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

## Walkthrough

**Declare the vocabulary.** OrderId and CustomerId are distinct nominal declarations. Their component value has the same representation, but their nominal types differ.

**Give the consumer a contract.** receiptFor accepts OrderId rather than Int. Receipt retains that distinction instead of erasing it back to an integer.

**Extract only at the boundary.** The display reads the component value. Display equality of 42 does not make the two identifiers interchangeable.

## Demonstration

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/nominal-identifier/main.telos
```

Expected output:

```text
order: 42
customer: 42
```

## Pattern selection

Use separate declarations for independent meanings; use indexed data for families sharing a representation and behavior; use static value indices for genuinely value-classified domains.

## Guarantees and limits

- Public construction does not imply existence or validity.
- Nominal semantics do not promise a storage layout.

The individual recipes develop these alternatives with their own complete source and relevant negative checks.

## Visual overview

![Nominal identity, shared representation](diagrams/domain-semantic-scalars-overview.diagram.svg)

Equal underlying representation does not imply interchangeability. The matrix describes intended admission, not observed diagnostics.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Nominal Identifier | OrderId and CustomerId; reject accidental interchange | [nominal-identifier.md](nominal-identifier.md) |
| Phantom-Indexed Identifier | EntityId<ProductKey> vs WarehouseKey; negative fixture | [phantom-indexed-identifier.md](phantom-indexed-identifier.md) |
| Static-Indexed Amount | USD vs EUR fiscal amounts; reject mixed addition | [static-indexed-amount.md](static-indexed-amount.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/foundation.telos](../../../../../../../examples/ecom/src/foundation.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/model.md](../../../../../../../docs/spec/lang/product/model.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

## Related historical material

- [domain/semantic-scalars.md](../semantic-scalars.md) — retained draft; extract relevant content without deleting unrelated discussion.

Legacy catalogue cross-references: D01, D08.
