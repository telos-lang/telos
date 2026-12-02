# Directed Witness

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent a permitted conversion with an explicit directional value.

## Scenario

A rate converts 100 units of USD to 90 units of EUR.

## Design and breakdown

Rate<F,T> owns a positive numerator and denominator behind a private constructor. convert consumes Amount<F> and yields Amount<T>.

## Complete source

File: [main.telos](examples/directed-witness/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data USD()
data EUR()
data Amount<C: Type>(_ minorUnits: Int)
data Rate<F: Type, T: Type> private(_ numerator: Int, _ denominator: Int)

impl<F, T> Rate<F, T> {
  Self.of(_ numerator: Int, over denominator: Int) -> Option<Rate<F, T>> {
    if numerator <= 0 or denominator <= 0 { return None }
    Some(Rate<F, T>(numerator, denominator))
  }

  convert(_ amount: Amount<F>) -> Amount<T>
    = Amount<T>((amount.minorUnits * numerator) ~/ denominator)
}

match Rate<USD, EUR>.of(9, over: 10) {
  Some(rate) => System.print(rate.convert(Amount<USD>(100)).minorUnits)
  None => System.print("invalid rate")
}
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/capabilities/evidence-value/examples/directed-witness/main.telos
```

Expected output (not observed execution):

```text
90
```

## Guarantees and obligations

The direction is typed; positivity is checked at creation. Integer truncation is a deliberate miniature policy, not general fiscal settlement.

## Alternatives and trade-offs

Use rational exact quantities and an explicit rounding policy for production settlement.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/construction.md)
- [Related repository source](../../../../../../../examples/ecom/src/authorization.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
