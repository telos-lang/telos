# Validated Boundary Value

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Move raw inputs through a single validating constructor before domain logic can consume them.

## Scenario

Positive amount 12 is admitted; zero is rejected.

## Design and breakdown

PositiveAmount hides its constructor. The boundary converts Int to Option<PositiveAmount>, and charge only accepts validated data.

## Complete source

File: [main.telos](examples/validated-boundary-value/main.telos). Requires a compatible Universe.

```telos
data PositiveAmount private(_ value: Int)

impl PositiveAmount {
  Self.of(_ raw: Int) -> Option<PositiveAmount> {
    if raw <= 0 { return None }
    Some(PositiveAmount(raw))
  }
}

fn charge(_ amount: PositiveAmount) -> Int = amount.value

match PositiveAmount.of(12) {
  Some(amount) => System.print(charge(amount))
  None => System.print("invalid")
}
match PositiveAmount.of(0) {
  Some(amount) => System.print(charge(amount))
  None => System.print("invalid")
}
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/validated-construction/examples/validated-boundary-value/main.telos
```

Expected output (not observed):

```text
12
invalid
```

## Guarantees and obligations

Construction establishes the stated positivity invariant; it does not prove affordability or protect arithmetic from overflow.

## Alternatives and trade-offs

Use Result when the boundary must retain distinct validation reasons.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/product/construction.md)
- [Related repository source](../../../../../../../examples/ecom/src/inventory.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
