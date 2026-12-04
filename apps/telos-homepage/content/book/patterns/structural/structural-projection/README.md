# Structural Projection

**Status: substantive design head; standalone representative implementation pending.**

## Central pattern

Accept the minimum shape, not an unnecessary nominal owner.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

### Named coordinate projection

![Named coordinate projection](diagrams/record-coordinate-projection.diagram.svg)

A consumer requires order and total. The left side shows the flat InvoiceFields alias from the Ecom source; the right side is an illustrative required view. The arrows show matching coordinates; they do not establish width subtyping.

## Visual overview

![Consumer-shaped record view](diagrams/structural-structural-projection-overview.diagram.svg)

A consumer requires only selected coordinates. Extra-field admission depends on the declared row contract.

### Union and intersection in the subtype order

![Union and intersection in the subtype order](diagrams/union-intersection-lattice.diagram.svg)

Selected algebraic relations for incomparable proper types A and B, with distinct displayed nodes. Union is their least upper bound, intersection their greatest lower bound. For some concrete choices nodes coincide; this is not the full type lattice.

## Representative design

A reporting function needs order and total, not customer, dates or internal references.

Specify the required record coordinates at the consumer boundary. Admit a wider shape only under the actual row/subtyping rules; do not erase the input to Any and recover fields by string.

## Guarantees and trade-offs

A named getter is not necessarily a structural component. Exact closed shape and width-admitting shape are different contracts. Use a nominal invoice if consumers require invoice identity rather than only its shape.

## Representative walkthrough

Read [Minimal Record View](minimal-record-view.md) for the source-oriented design and expected demonstration. A record with the required fields and a permitted extra field produces the same report; a missing total or incompatible total type is rejected. This is not an execution receipt.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Minimal Record View | Report consumes required fields; extra fields allowed where specified | [minimal-record-view.md](minimal-record-view.md) |
| Row-Preserving Transform | Add audit field while retaining a captured row | [row-preserving-transform.md](row-preserving-transform.md) |
| Authorized Decomposition | Project getter-visible component; hidden slot negative | [authorized-decomposition.md](authorized-decomposition.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/product_shapes.telos](../../../../../../../examples/ecom/src/product_shapes.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/typing/tuple-and-record-typing.md](../../../../../../../docs/spec/lang/typing/tuple-and-record-typing.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: S03.
