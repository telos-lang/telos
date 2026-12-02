# Typed Variadic

**Status: substantive head draft; representative source unverified.**

## Central pattern

Carry heterogeneous argument and result lanes without erasure.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

### Argument coordinates bind to selector lanes

![Argument coordinates bind to selector lanes](diagrams/pack-selector-mapping.diagram.svg)

Illustrative mapping of the complete replay example. Positions match in order and named arguments retain their labels; this diagram does not implement binding.

## Visual overview

![Argument replay lanes](diagrams/structural-typed-variadics-overview.diagram.svg)

Complete replay preserves positional and keyed lanes, not just the number of arguments.

### Complete Pack replay retains both lanes

![Complete Pack replay retains both lanes](diagrams/report-pack-lanes.diagram.svg)

The miniature Pack(7, 300, currency: USD, audited: true) carries two positional and two keyed arguments. Complete replay preserves the lane distinction and labels.

## Representative design

Retain the types and arity of an arbitrary positional row.

ReportRow<*Ts> stores a Pack<*Ts>; reportRow captures the type sequence from its variadic arguments.

### Complete miniature

From [the representative recipe](heterogeneous-row.md) and its [source](examples/heterogeneous-row/main.telos).

```telos
data ReportRow<*Ts>(_ cells: Pack<*Ts>)

fn reportRow<*Ts>(*cells: *Ts) -> ReportRow<*Ts> {
  ReportRow<*Ts>(cells)
}

let row: ReportRow<Int, String, Bool> = reportRow(7, "USD", true)
System.print(row.cells.size)
```

Expected behavior:

```text
3
```

### Design forces and selection

The type sequence is positional, not a collection of homogeneous elements. The compiler must preserve pack arity and order. Use List<T> for arbitrary-length homogeneous runtime collections.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Heterogeneous Row | ReportRow<*Ts> retains cell types | [heterogeneous-row.md](heterogeneous-row.md) |
| Positional Expansion | Replay positional pack | [positional-expansion.md](positional-expansion.md) |
| Labeled Expansion | Pass labeled pack separately | [labeled-expansion.md](labeled-expansion.md) |
| Complete Pack Replay | Preserve both lanes; negative report arity | [complete-pack-replay.md](complete-pack-replay.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/report_packs.telos](../../../../../../../examples/ecom/src/report_packs.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/type-level-domains.md](../../../../../../../docs/spec/lang/typing/type-level-domains.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: S04.

### PositionalPackView · source declaration

![PositionalPackView · source declaration](diagrams/source-declaration-bddda21987abacbacca9.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.

### LabeledPackView · source declaration

![LabeledPackView · source declaration](diagrams/source-declaration-e35eb1951e753c160359.diagram.svg)

Automatically projected from the lexical source outline. Signatures and source lines are retained as written; membership, visibility, conformance and compiler identity are not resolved.
