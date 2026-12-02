# Interpreter

**Status: substantive head draft; representative source unverified.**

## Central pattern

Separate description of computation from execution.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![One description, independent interpreters](diagrams/algebraic-interpreter-overview.diagram.svg)

Interpreters depend on a shared description and own their respective effects.

## Representative design

Separate a description of arithmetic from the act of evaluating it.

Expr is a closed recursive data algebra. evaluate recursively eliminates its cases without external dependencies.

### Complete miniature

From [the representative recipe](pure-interpreter.md) and its [source](examples/pure-interpreter/main.telos).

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

Expected behavior:

```text
7
```

### Design forces and selection

Purity is an application law here, not inferred merely from data syntax. Deep recursion and integer overflow need separate treatment. Use direct arithmetic when there is no need to inspect or reinterpret the expression.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Pure Interpreter | Evaluate expression or query without external effects | [pure-interpreter.md](pure-interpreter.md) |
| State-Transition Interpreter | SimulationCommand returns new snapshot explicitly | [state-transition-interpreter.md](state-transition-interpreter.md) |
| Alternative Interpreter | Same command algebra interpreted by simulation and real provider | [alternative-interpreter.md](alternative-interpreter.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/commands.telos](../../../../../../../examples/ecom/src/commands.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/sums-and-variants.md](../../../../../../../docs/spec/lang/product/sums-and-variants.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: A04.
