# Invariant Testing

**Status: substantive head draft; representative source unverified.**

## Central pattern

Check semantic laws as well as positive and negative typing.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Evidence obligations for a pattern](diagrams/verification-invariant-testing-overview.diagram.svg)

Syntax, type evidence and behavioral evidence are different verification obligations.

## Representative design

Check an invariant across a bounded input domain instead of testing one happy path.

The loop enumerates a finite domain, compares the reconstructed balance to the initial value and counts failures.

### Complete miniature

From [the representative recipe](property-invariant.md) and its [source](examples/property-invariant/main.telos).

```telos
data Stock(_ onHand: Int, _ reserved: Int)

impl Stock {
  reserve(_ count: Int) -> Stock = Stock(onHand, reserved + count)
  release(_ count: Int) -> Stock = Stock(onHand, reserved - count)
}

let original = Stock(10, 0)
let mut count = 0
let mut failures = 0
while count <= original.onHand {
  let recovered = original.reserve(count).release(count)
  if not (original === recovered) { failures = failures + 1 }
  count = count + 1
}
System.print(failures)
```

Expected behavior:

```text
0
```

### Design forces and selection

This is a bounded law check, not a universal proof or a randomized property-testing framework. Add boundary and invalid-input tests, and test the real implementation rather than duplicating it in an oracle.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Property Invariant | Reserve/release laws; bounded or generated inputs | [property-invariant.md](property-invariant.md) |
| Compile-Negative | Wrong ID or incompatible pipeline; intended diagnostic | [compile-negative.md](compile-negative.md) |
| Boundary Value | Zero, negative and overflow-sensitive inputs | [boundary-value.md](boundary-value.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/properties.telos](../../../../../../../examples/ecom/src/properties.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/traits/iteration.md](../../../../../../../docs/spec/lang/traits/iteration.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: V01, V02.
