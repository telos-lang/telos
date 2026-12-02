# Computed Property

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Derive information from semantic state instead of storing a redundant independent component.

## Scenario

Four items at 250 minor units each cost 1000.

## Design and breakdown

PurchaseTerms stores quantity and unit price; total is an ordinary property defined in impl, not a constructor coordinate.

## Complete source

File: [main.telos](examples/computed-property/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data PurchaseTerms(_ quantity: Int, _ unitPrice: Int)

impl PurchaseTerms {
  total -> Int = quantity * unitPrice
}

let terms = PurchaseTerms(4, 250)
System.print(terms.total)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-product/examples/computed-property/main.telos
```

Expected output (not observed execution):

```text
1000
```

## Guarantees and obligations

The equation holds by implementation, not by a proof of monetary overflow safety. There is no separate total component to become stale.

## Alternatives and trade-offs

Store a total only when it records independent historical evidence, such as a finalized invoice.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/model.md)
- [Related repository source](../../../../../../../examples/ecom/src/product_shapes.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
