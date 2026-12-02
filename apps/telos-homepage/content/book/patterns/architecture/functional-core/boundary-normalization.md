# Boundary Normalization

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Convert transport coordinates into an admitted domain input before business computation.

## Scenario

A quantity and price from a request produce a valid line or an invalid outcome.

## Design and breakdown

normalize checks quantities and prices, privately builds Line, and computes subtotal separately from external handling.

## Complete source

File: [main.telos](examples/boundary-normalization/main.telos). Requires a compatible Universe.

```telos
data RawLine(_ quantity: Int, _ unitPrice: Int)
data Line private(_ quantity: Int, _ unitPrice: Int)

impl Line {
  Self.normalize(_ raw: RawLine) -> Option<Line> {
    if raw.quantity <= 0 or raw.unitPrice < 0 { return None }
    Some(Line(raw.quantity, raw.unitPrice))
  }

  subtotal -> Int = quantity * unitPrice
}

match Line.normalize(RawLine(4, 250)) {
  Some(line) => System.print(line.subtotal)
  None => System.print("invalid")
}
match Line.normalize(RawLine(0, 250)) {
  Some(line) => System.print(line.subtotal)
  None => System.print("invalid")
}
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/architecture/functional-core/examples/boundary-normalization/main.telos
```

Expected output (not observed):

```text
1000
invalid
```

## Guarantees and obligations

The miniature validates range only; real transport decoding, numeric limits and authorization are separate concerns.

## Alternatives and trade-offs

Use a Result error taxonomy when a client must distinguish malformed quantity and price.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/objects/values.md)
- [Related repository source](../../../../../../../examples/ecom/src/workflows.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
