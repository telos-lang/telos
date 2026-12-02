# Property Invariant

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Check an invariant across a bounded input domain instead of testing one happy path.

## Scenario

Reserve and release every admissible quantity from a stock of 10; availability must recover.

## Design and breakdown

The loop enumerates a finite domain, compares the reconstructed balance to the initial value and counts failures.

## Complete source

File: [main.telos](examples/property-invariant/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Stock(_ onHand: Int, _ reserved: Int)

impl Stock {
  reserve(_ count: Int) -> Stock = Stock(onHand, reserved + count)
  release(_ count: Int) -> Stock = Stock(onHand, reserved - count)
}

let original = Stock(10, 0)
let mut count = 0
let mut failures = 0
while count <= original.onHand {
  let recovered = original.reserve(count).release(count)
  if not (original === recovered) { failures = failures + 1 }
  count = count + 1
}
System.print(failures)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/verification/invariant-testing/examples/property-invariant/main.telos
```

Expected output (not observed execution):

```text
0
```

## Guarantees and obligations

This is a bounded law check, not a universal proof or a randomized property-testing framework.

## Alternatives and trade-offs

Add boundary and invalid-input tests, and test the real implementation rather than duplicating it in an oracle.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Related repository source](../../../../../../../examples/ecom/src/properties.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
