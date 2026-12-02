# Semantic Product

**Status: substantive head draft; representative source unverified.**

## Central pattern

Choose domain-owned structural state and coordinates.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

### Structural state and behavioral observation

![Structural state and behavioral observation](diagrams/settlement-product-anatomy.diagram.svg)

The private-looking internal component remains part of the declared state. The observation method is not a fourth coordinate. This figure describes the source declaration, not an observed runtime result.

## Visual overview

![Product state and derived behavior](diagrams/domain-semantic-product-overview.diagram.svg)

Illustrative product anatomy. Computed behavior does not add another stored coordinate.

## Representative design

Represent a domain-owned ordered set of coordinates as one nominal value.

Point defines positional components; moved constructs another Point instead of returning an untyped pair.

### Complete miniature

From [the representative recipe](ordered-value.md) and its [source](examples/ordered-value/main.telos).

```telos
data Point(_ x: Int, _ y: Int)

impl Point {
  moved(_ dx: Int, _ dy: Int) -> Point = Point(x + dx, y + dy)
}

let origin = Point(3, 4)
let shifted = origin.moved(2, -1)
System.print(shifted.x)
System.print(shifted.y)
```

Expected behavior:

```text
5
3
```

### Design forces and selection

Coordinate order is part of the constructor contract. Units and coordinate-system validity are application obligations. Choose a keyed product when caller-visible names matter more than positional order.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Ordered Value | Point or money; positional coordinates and exact identity | [ordered-value.md](ordered-value.md) |
| Keyed Value | Named address or order metadata; field identity | [keyed-value.md](keyed-value.md) |
| Computed Property | Purchase terms total; no extra semantic storage | [computed-property.md](computed-property.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/product_shapes.telos](../../../../../../../examples/ecom/src/product_shapes.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/model.md](../../../../../../../docs/spec/lang/product/model.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: D02.
