# Static-Indexed Amount

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Keep currency identity in the type rather than checking a currency tag at each arithmetic operation.

## Scenario

Two USD minor-unit amounts, 120 and 30, produce 150. EUR is a different domain.

## Design and breakdown

Currency is a const sum; Amount<C: Currency> carries a static value index, not a phantom type parameter. plus admits exactly the same classifier. The fiscal package uses the same design.

## Complete source

File: [main.telos](examples/static-indexed-amount/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
const data Currency {
  USD
  EUR
}

const data Amount<C: Currency>(_ minorUnits: Int)

impl<C: Currency> Amount<C> {
  const plus(_ other: Amount<C>) -> Amount<C>
    = Amount<C>(minorUnits + other.minorUnits)
}

let total = Amount<Currency::USD>(120).plus(Amount<Currency::USD>(30))
System.print(total.minorUnits)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/static-indexed-amount/main.telos
```

Expected output (not observed execution):

```text
150
```

## Negative fixture

The following separate program must be rejected for the incompatible domain or phase, rather than for an unrelated syntax or bootstrap failure.

File: [reject.telos](examples/static-indexed-amount/reject.telos).

```telos compile_fail
const data Currency {
  USD
  EUR
}

const data Amount<C: Currency>(_ minorUnits: Int)

impl<C: Currency> Amount<C> {
  const plus(_ other: Amount<C>) -> Amount<C>
    = Amount<C>(minorUnits + other.minorUnits)
}

let invalid = Amount<Currency::USD>(120).plus(Amount<Currency::EUR>(30))
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/domain/semantic-scalars/examples/static-indexed-amount/reject.telos
```

## Guarantees and obligations

The index prevents accidental mixing but does not validate rounding, overflow or currency conversion.

## Alternatives and trade-offs

Use a directed exchange-rate value when conversion is intended; use an unindexed amount only if currency is fixed by the surrounding contract.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/model.md)
- [Related repository source](../../../../../../../examples/ecom/src/fiscal.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
