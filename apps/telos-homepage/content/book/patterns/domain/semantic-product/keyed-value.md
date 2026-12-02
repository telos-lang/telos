# Keyed Value

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent semantically named coordinates with a keyed nominal product.

## Scenario

A shipment label contains a street and postal code; neither is identified by position.

## Design and breakdown

Address uses named construction and projections. The labels, not the declaration order, communicate meaning.

## Complete source

File: [main.telos](examples/keyed-value/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Address {
  street: String
  postalCode: String
}

let address = Address {
  postalCode: "34000",
  street: "Main Street"
}
System.print(address.street)
System.print(address.postalCode)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-product/examples/keyed-value/main.telos
```

Expected output (not observed execution):

```text
Main Street
34000
```

## Guarantees and obligations

Field names do not establish postal validity. The nominal owner remains distinct from other products with the same fields.

## Alternatives and trade-offs

Use a tuple for a local positional result, or a record when nominal identity is unnecessary.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/model.md)
- [Related repository source](../../../../../../../examples/ecom/src/product_shapes.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
