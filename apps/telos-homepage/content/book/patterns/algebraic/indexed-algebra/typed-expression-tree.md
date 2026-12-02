# Typed Expression Tree

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Represent expression types in the algebra rather than checking operand tags during evaluation.

## Scenario

Integer and boolean expressions evaluate to their exact result domains.

## Design and breakdown

Expression<T> specifies result indices on each case; evaluate restores T through case elimination.

## Complete source

File: [main.telos](examples/typed-expression-tree/main.telos). Requires a compatible Universe.

```telos
data Expression<T: Type> {
  Integer(_ value: Int) -> Expression<Int>
  Boolean(_ value: Bool) -> Expression<Bool>
  Add(_ left: Expression<Int>, _ right: Expression<Int>) -> Expression<Int>
}

fn eval<T: Type>(_ expression: Expression<T>) -> T {
  match expression {
    Integer(value) => value
    Boolean(value) => value
    Add(left, right) => eval(left) + eval(right)
  }
}

let answer: Int = eval(Add(Integer(3), Integer(4)))
let flag: Bool = eval(Boolean(true))
System.print(answer)
System.print(flag)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/algebraic/indexed-algebra/examples/typed-expression-tree/main.telos
```

Expected output (not observed):

```text
7
true
```

## Negative fixture

A Boolean expression cannot be used as an integer operand. File: [reject.telos](examples/typed-expression-tree/reject.telos).

```telos compile_fail
data Expression<T: Type> {
  Integer(_ value: Int) -> Expression<Int>
  Boolean(_ value: Bool) -> Expression<Bool>
  Add(_ left: Expression<Int>, _ right: Expression<Int>) -> Expression<Int>
}

fn eval<T: Type>(_ expression: Expression<T>) -> T {
  match expression {
    Integer(value) => value
    Boolean(value) => value
    Add(left, right) => eval(left) + eval(right)
  }
}

let invalid: Expression<Int> = Add(Boolean(true), Integer(4))
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/algebraic/indexed-algebra/examples/typed-expression-tree/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

The accepted indexed-sum model must supply branch-local index refinement. The demo does not prove full evaluator coverage.

## Alternatives and trade-offs

Use an unindexed tree when invalid expressions must be represented during parsing, then type-check into an indexed tree.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/commands.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
