# Variant-Specific Behavior

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Provide one observation of a closed sum whose result depends on the selected case.

## Scenario

A literal expression and a negated expression both support eval.

## Design and breakdown

Define eval on the sum root in impl and exhaustively match self. This is shared method behavior, not a shared constructor coordinate.

## Complete source

File: [main.telos](examples/variant-specific-behavior/main.telos). Requires a compatible Universe.

```telos
data Expression {
  Literal(_ value: Int)
  Negated(_ expression: Expression)
}

impl Expression {
  eval -> Int {
    match self {
      Literal(value) => value
      Negated(expression) => -expression.eval
    }
  }
}

let expression: Expression = Negated(Literal(8))
System.print(expression.eval)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/closed-sum/examples/variant-specific-behavior/main.telos
```

Expected output (not observed):

```text
-8
```

## Guarantees and obligations

Exhaustiveness and return type are static obligations. Arithmetic and recursion limits remain runtime concerns.

## Alternatives and trade-offs

Use a separate interpreter when multiple independent operations should consume the same syntax.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/authorization.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
