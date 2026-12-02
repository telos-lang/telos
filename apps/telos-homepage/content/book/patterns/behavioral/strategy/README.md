# Strategy

**Status: substantive head draft; representative source unverified.**

## Central pattern

Supply interchangeable executable behavior with a precise contract.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Inject behavior through a callable](diagrams/behavioral-strategy-overview.diagram.svg)

Concrete strategies fit a callable contract; that contract alone does not guarantee purity.

## Representative design

Inject a decision as a typed callable instead of introducing a hierarchy of policy classes.

quote accepts a callable with Int input and result; the closure captures the reduction from its environment.

### Complete miniature

From [the representative recipe](closure-strategy.md) and its [source](examples/closure-strategy/main.telos).

```telos
fn quote(_ total: Int, using policy: (Int) -> Int) -> Int {
  policy.call(total)
}

let reduction = 20
let net = quote(100, using: |amount| { amount - reduction })
System.print(net)
```

Expected behavior:

```text
80
```

### Design forces and selection

Callable shape preserves input and output typing. Captured state, purity and valid discount bounds remain application obligations. Use a named policy data type when the policy must be serialized, compared or reflected on.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Closure Strategy | Capture pricing context; verify parameter labels | [closure-strategy.md](closure-strategy.md) |
| Callable Value Strategy | Domain policy value implements call | [callable-value-strategy.md](callable-value-strategy.md) |
| Dispatch Strategy | Runtime variant selects typed operation arm | [dispatch-strategy.md](dispatch-strategy.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/dispatch_pricing.telos](../../../../../../../examples/ecom/src/dispatch_pricing.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/callables/callable-values.md](../../../../../../../docs/spec/lang/callables/callable-values.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: B01.
