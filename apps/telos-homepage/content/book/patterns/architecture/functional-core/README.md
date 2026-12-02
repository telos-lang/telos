# Functional Core

**Status: substantive head draft; representative source unverified.**

## Central pattern

Separate domain computation from environmental effects.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Pure decision and effect boundary](diagrams/architecture-functional-core-overview.diagram.svg)

Decisions are values; the shell owns external effects and failure translation.

## Representative design

Move business decisions into a function over explicit inputs, then execute external effects in an orchestration boundary.

The commerce checkout workflow models request, stock, rules and decisions as arguments. Return an explicit outcome and let the shell handle repository publication or actual payment calls.

## Guarantees and trade-offs

A function is not automatically pure. Real provider calls, time, randomness and mutable aliases must be made explicit. Use a state-transition interpreter when requests themselves must be stored or replayed.

## Representative walkthrough

Read [Imperative Shell](imperative-shell.md) for the source-oriented design and expected demonstration. Identical inputs and policy produce the same domain decision; effect failure is handled by the shell rather than changing the pure calculation silently. This is not an execution receipt.

## Complete representative example

Convert transport coordinates into an admitted domain input before business computation. normalize checks quantities and prices, privately builds Line, and computes subtotal separately from external handling.

Source: [main.telos](examples/boundary-normalization/main.telos); see [Boundary Normalization](boundary-normalization.md).

```telos
data RawLine(_ quantity: Int, _ unitPrice: Int)
data Line private(_ quantity: Int, _ unitPrice: Int)

impl Line {
  Self.normalize(_ raw: RawLine) -> Option<Line> {
    if raw.quantity <= 0 or raw.unitPrice < 0 { return None }
    Some(Line(raw.quantity, raw.unitPrice))
  }

  subtotal -> Int = quantity * unitPrice
}

match Line.normalize(RawLine(4, 250)) {
  Some(line) => System.print(line.subtotal)
  None => System.print("invalid")
}
match Line.normalize(RawLine(0, 250)) {
  Some(line) => System.print(line.subtotal)
  None => System.print("invalid")
}
```

Expected output (not observed):

```text
1000
invalid
```

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Imperative Shell | Validate and compute then perform external persistence | [imperative-shell.md](imperative-shell.md) |
| Boundary Normalization | Decode transport data into precise domain types | [boundary-normalization.md](boundary-normalization.md) |
| Transactional Outbox | Persist state and message atomically under explicit storage contract | [transactional-outbox.md](transactional-outbox.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/workflows.telos](../../../../../../../examples/ecom/src/workflows.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/objects/values.md](../../../../../../../docs/spec/lang/objects/values.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: X01.
