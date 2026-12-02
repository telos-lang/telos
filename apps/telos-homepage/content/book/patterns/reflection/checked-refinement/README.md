# Checked Refinement

**Status: substantive head draft; representative source unverified.**

## Central pattern

Establish membership facts at dynamic boundaries.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Runtime membership and evidence](diagrams/reflection-checked-refinement-overview.diagram.svg)

A successful fixed-target membership test permits refinement; a failed test grants no positive witness.

### Refinement narrows the static type

![Refinement narrows the static type](diagrams/nominal-refinement-order.diagram.svg)

Selected subtype relations of the illustrative Identifier data type. A successful membership test admits the narrower Identifier observation. The arrows are subtype facts, not control-flow transitions.

## Representative design

Narrow a broad value through a compiler-recognized membership test before reading a specific component.

The subject has type Any. The successful is branch admits the Identifier projection; the false branch handles non-membership.

### Complete miniature

From [the representative recipe](flow-refinement.md) and its [source](examples/flow-refinement/main.telos).

```telos
data Identifier(_ value: Int)

fn describe(_ candidate: Any) -> String {
  if candidate is Identifier {
    return "\(candidate.value)"
  }
  "not an identifier"
}

System.print(describe(Identifier(7)))
System.print(describe("other"))
```

Expected behavior:

```text
7
not an identifier
```

### Design forces and selection

A failed proof of subtype is not proof of disjointness. Runtime tests require a testable semantic target. Use a closed sum and match when all alternatives are known and controlled.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Flow Refinement | value is T; true and false branches | [flow-refinement.md](flow-refinement.md) |
| Runtime Type Witness | Runtime-selected TestOf target; implementation gate | [runtime-type-witness.md](runtime-type-witness.md) |
| Checked Dynamic Send | Validate result contract; terminal miss | [checked-dynamic-send.md](checked-dynamic-send.md) |

## Source and verification notes

- Source seed: [docs/spec/lang/typing/type-tests.md](../../../../../../../docs/spec/lang/typing/type-tests.md). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/type-tests.md](../../../../../../../docs/spec/lang/typing/type-tests.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: R02.
