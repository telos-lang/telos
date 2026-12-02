# Static Computation

**Status: substantive head draft; representative source unverified.**

## Central pattern

Compute eligible values and types at compile time while preserving phase semantics.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

### Compile-time construction and runtime reuse

![Compile-time construction and runtime reuse](diagrams/payment-terms-evaluation.diagram.svg)

The source defines PaymentTerms with defaults observing earlier components and a const standardTerms value. Runtime observation is depicted conceptually; no static evaluation or execution result is asserted by this figure.

## Visual overview

![Compile-time evaluation and runtime use](diagrams/static-static-computation-overview.diagram.svg)

Eligible const computation produces a value reusable at runtime; not every runtime operation is const.

## Representative design

Share a deterministic arithmetic definition between static and runtime evaluation.

Use a const-eligible declaration and call with closed static arguments; call the same admitted operation with runtime inputs. Keep phase-specific resources out of the function.

## Guarantees and trade-offs

Const syntax alone does not imply evaluator support for every operation. Compile-time resource bounds and numeric representation must agree with runtime semantics. Precompute only when static eligibility and cost are justified; avoid duplicating formulas in two implementations.

## Representative walkthrough

Read [Cross-Phase Function](cross-phase-function.md) for the source-oriented design and expected demonstration. The same exact arithmetic inputs produce equal results in both phases. This is not an execution receipt.

## Complete representative example

Use the same eligible function at compile time and at runtime. const fn admits static invocation. A const binding calls add with closed inputs; a normal function calls the same definition with a runtime parameter.

Source: [main.telos](examples/cross-phase-function/main.telos); see [Cross-Phase Function](cross-phase-function.md).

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

Expected output (not observed):

```text
42
42
true
```

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Type-Level Function | Compute pack arity or derived type | [type-level-function.md](type-level-function.md) |
| Proof-Refining Specialization | Branch using established static proposition | [proof-refining-specialization.md](proof-refining-specialization.md) |
| Cross-Phase Function | Same const arithmetic runtime and static | [cross-phase-function.md](cross-phase-function.md) |
| Precomputed Table | Eligible bounded static table; resource limits | [precomputed-table.md](precomputed-table.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/fiscal.telos](../../../../../../../examples/ecom/src/fiscal.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/static-evaluation.md](../../../../../../../docs/spec/lang/typing/static-evaluation.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: T01, T02, T03.
