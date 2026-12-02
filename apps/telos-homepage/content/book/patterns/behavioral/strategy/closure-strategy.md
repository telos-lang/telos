# Closure Strategy

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Inject a decision as a typed callable instead of introducing a hierarchy of policy classes.

## Scenario

A discount strategy captures a fixed reduction of 20 and applies it to 100.

## Design and breakdown

quote accepts a callable with Int input and result; the closure captures the reduction from its environment.

## Complete source

File: [main.telos](examples/closure-strategy/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
fn quote(_ total: Int, using policy: (Int) -> Int) -> Int {
  policy.call(total)
}

let reduction = 20
let net = quote(100, using: |amount| { amount - reduction })
System.print(net)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/behavioral/strategy/examples/closure-strategy/main.telos
```

Expected output (not observed execution):

```text
80
```

## Guarantees and obligations

Callable shape preserves input and output typing. Captured state, purity and valid discount bounds remain application obligations.

## Alternatives and trade-offs

Use a named policy data type when the policy must be serialized, compared or reflected on.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/callables/callable-values.md)
- [Related repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
