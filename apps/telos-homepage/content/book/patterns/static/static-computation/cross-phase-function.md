# Cross-Phase Function

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Use the same eligible function at compile time and at runtime.

## Scenario

Compute the sum of two exact integers in both phases and compare.

## Design and breakdown

const fn admits static invocation. A const binding calls add with closed inputs; a normal function calls the same definition with a runtime parameter.

### Compile-time construction and runtime reuse

![Compile-time construction and runtime reuse](diagrams/payment-terms-evaluation.diagram.svg)

The source defines PaymentTerms with defaults observing earlier components and a const standardTerms value. Runtime observation is depicted conceptually; no static evaluation or execution result is asserted by this figure.

## Complete source

File: [main.telos](examples/cross-phase-function/main.telos). Requires a compatible Universe.

```telos
const fn add(_ left: Int, _ right: Int) -> Int = left + right

const expected = add(20, 22)

fn compute(_ value: Int) -> Int {
  add(value, 22)
}

let actual = compute(20)
System.print(expected)
System.print(actual)
System.print(expected == actual)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/static/static-computation/examples/cross-phase-function/main.telos
```

Expected output (not observed):

```text
42
42
true
```

## Guarantees and obligations

The parse receipt does not prove static evaluation occurred. Semantic and artifact evidence must distinguish constant evaluation from runtime fallback.

## Alternatives and trade-offs

Use ordinary fn when operations depend on phase-ineligible effects.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/typing/static-evaluation.md)
- [Related repository source](../../../../../../../examples/ecom/src/fiscal.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
