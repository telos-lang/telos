# Record Fragment

**Status: spec-level complete-source draft; existing debug parser rejected the source; execution blocked.**

## Intent

Reuse named structural coordinates without manufacturing a superclass.

## Scenario

An invoice combines identity and dates with a total.

## Design and breakdown

Record aliases define independent fragments; ** expansion contributes named components to the invoice's shape.

### Record expansion with member-level mapping

![Record expansion with member-level mapping](diagrams/invoice-coordinate-expansion.diagram.svg)

The actual InvoiceFields declaration expands DocumentIdentity and DocumentDates, then adds total. Each named coordinate retains its provenance and type.

## Complete source

File: [main.telos](examples/record-fragment/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
type Identity = {
  order: Int,
  customer: Int
}
type Dates = {
  issuedAt: Int,
  dueAt: Int
}
type InvoiceFields = {
  **Identity
  **Dates
  total: Int
}
data Invoice {
  **InvoiceFields
}

let invoice = Invoice {
  order: 1,
  customer: 2,
  issuedAt: 0,
  dueAt: 30,
  total: 1000
}
System.print(invoice.customer)
System.print(invoice.total)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/structural/shape-composition/examples/record-fragment/main.telos
```

Expected output (not observed execution):

```text
2
1000
```

## Guarantees and obligations

Expansion is structural, not nominal inheritance. Duplicate names and incompatible component declarations need rejection.

## Alternatives and trade-offs

Use a nested named product if a fragment has its own lifecycle or must remain independently identifiable.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/composition.md)
- [Related repository source](../../../../../../../examples/ecom/src/product_shapes.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

### Observed parser blocker

The existing debug binary returned:

```text
Error: record row tail or remainder must be the last entry in record type (at bytes 135..137)
```

The authoritative owner describes the intended syntax; this receipt does not establish whether the latest compiler source has the same limitation.
