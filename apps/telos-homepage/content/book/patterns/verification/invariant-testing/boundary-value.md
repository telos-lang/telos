# Boundary Value

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Test values at and immediately around an admitted boundary.

## Scenario

A positive quantity factory must reject -1 and 0 but accept 1.

## Design and breakdown

The validation test probes the transition from invalid to valid rather than choosing only a typical number.

## Complete source

File: [main.telos](examples/boundary-value/main.telos). Requires a compatible Universe.

```telos
data Quantity private(_ count: Int)

impl Quantity {
  Self.of(_ count: Int) -> Option<Quantity> {
    if count <= 0 { return None }
    Some(Quantity(count))
  }
}

System.print(Quantity.of(-1).isNone)
System.print(Quantity.of(0).isNone)
System.print(Quantity.of(1).isSome)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/verification/invariant-testing/examples/boundary-value/main.telos
```

Expected output (not observed):

```text
true
true
true
```

## Guarantees and obligations

Boundary tests do not prove all values or overflow behavior. Add an upper-bound check when the representation is bounded.

## Alternatives and trade-offs

Use bounded enumeration for a small complete domain or generated law tests for broader exploration.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/traits/iteration.md)
- [Related repository source](../../../../../../../examples/ecom/src/properties.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
