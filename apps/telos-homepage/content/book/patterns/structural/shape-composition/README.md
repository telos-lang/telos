# Shape Composition

**Status: substantive head draft; representative source is specification-level and blocked by the existing debug parser.**

## Central pattern

Reuse structural components and keep coordinate lanes distinct.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Record fragment composition

![Identity and Audited expanded into flat StoredEntity fields](diagrams/record-expansion.diagram.svg)

The resulting keyed record shape contains three fields, not two nested product components. The origin labels show provenance only.

### Record expansion with member-level mapping

![Record expansion with member-level mapping](diagrams/invoice-coordinate-expansion.diagram.svg)

The actual InvoiceFields declaration expands DocumentIdentity and DocumentDates, then adds total. Each named coordinate retains its provenance and type.

## Representative design

Reuse named structural coordinates without manufacturing a superclass.

Record aliases define independent fragments; ** expansion contributes named components to the invoice's shape.

### Complete miniature

From [the representative recipe](record-fragment.md) and its [source](examples/record-fragment/main.telos).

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

Expected behavior:

```text
2
1000
```

### Design forces and selection

Expansion is structural, not nominal inheritance. Duplicate names and incompatible component declarations need rejection. Use a nested named product if a fragment has its own lifecycle or must remain independently identifiable.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Record Fragment | Identity and audit record shapes; duplicate keys rejected | [record-fragment.md](record-fragment.md) |
| Tuple Prefix | XY extended with Z; preserve ordinal order | [tuple-prefix.md](tuple-prefix.md) |
| Nominal Product Expansion | Location components reused without nominal inheritance | [nominal-product-expansion.md](nominal-product-expansion.md) |
| Constructor Shape Forwarding | Class/header super shape; verify owner and labels | [constructor-shape-forwarding.md](constructor-shape-forwarding.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/product_shapes.telos](../../../../../../../examples/ecom/src/product_shapes.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/composition.md](../../../../../../../docs/spec/lang/product/composition.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: S01, S02.
