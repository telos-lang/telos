# Ordered Value

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent a domain-owned ordered set of coordinates as one nominal value.

## Scenario

A point has x=3 and y=4; a translated point retains coordinate order.

## Design and breakdown

Point defines positional components; moved constructs another Point instead of returning an untyped pair.

## Complete source

File: [main.telos](examples/ordered-value/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Point(_ x: Int, _ y: Int)

impl Point {
  moved(_ dx: Int, _ dy: Int) -> Point = Point(x + dx, y + dy)
}

let origin = Point(3, 4)
let shifted = origin.moved(2, -1)
System.print(shifted.x)
System.print(shifted.y)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/semantic-product/examples/ordered-value/main.telos
```

Expected output (not observed execution):

```text
5
3
```

## Negative fixture

The second ordered coordinate must be Int. File: [reject.telos](examples/ordered-value/reject.telos).

```telos compile_fail
data Point(_ x: Int, _ y: Int)

impl Point {
  moved(_ dx: Int, _ dy: Int) -> Point = Point(x + dx, y + dy)
}

let invalid = Point(3, "four")
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/domain/semantic-product/examples/ordered-value/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

Coordinate order is part of the constructor contract. Units and coordinate-system validity are application obligations.

## Alternatives and trade-offs

Choose a keyed product when caller-visible names matter more than positional order.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/model.md)
- [Related repository source](../../../../../../../examples/ecom/src/product_shapes.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Semantic check attempt](../../../verification/receipts/pattern-expansion-check-attempt.json): timed out after 25 seconds without a diagnostic; acceptance remains unverified.
