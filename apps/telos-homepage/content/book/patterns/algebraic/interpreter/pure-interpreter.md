# Pure Interpreter

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Separate a description of arithmetic from the act of evaluating it.

## Scenario

A literal and an addition node evaluate to 7.

## Design and breakdown

Expr is a closed recursive data algebra. evaluate recursively eliminates its cases without external dependencies.

## Complete source

File: [main.telos](examples/pure-interpreter/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Expr {
  Literal(_ value: Int)
  Add(_ left: Expr, _ right: Expr)
}

fn evaluate(_ expression: Expr) -> Int {
  match expression {
    Literal(value) => value
    Add(left, right) => evaluate(left) + evaluate(right)
  }
}

System.print(evaluate(Add(Literal(3), Literal(4))))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/algebraic/interpreter/examples/pure-interpreter/main.telos
```

Expected output (not observed execution):

```text
7
```

## Guarantees and obligations

Purity is an application law here, not inferred merely from data syntax. Deep recursion and integer overflow need separate treatment.

## Alternatives and trade-offs

Use direct arithmetic when there is no need to inspect or reinterpret the expression.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/commands.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
