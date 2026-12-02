# Multimethod

**Status: substantive head draft; representative source unverified.**

## Central pattern

Select behavior using multiple typed inputs without manual visitor plumbing.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Dispatch coverage at a glance

![Expected selected route for Physical or Digital offering and Store or Online channel](diagrams/route-coverage.diagram.svg)

The Physical/Online cell has an explicit intersection arm. Without it, the two overlapping specialized arms require coherence resolution. Selected cases only; not a test receipt.

### Two-dimensional route resolution

![Two-dimensional route resolution](diagrams/route-resolution-space.diagram.svg)

Explore four argument combinations from the commerce route set. Each authored case displays applicability and the most specific expected implementation. This is not a runtime execution receipt.

## Representative design

Make overlapping runtime dispatch cases explicit instead of relying on arbitrary declaration order.

Engine declares a root route, two axis-specific routes and a route for their intersection. A root-typed input can select the intersection.

### Complete miniature

From [the representative recipe](intersection-route.md) and its [source](examples/intersection-route/main.telos).

```telos
data Product {
  Physical
  Digital
}
data Channel {
  Store
  Online
}
data Engine()

impl Engine {
  route(_ product: Product, channel: Channel) -> String = "general"
  route(_ product: Product::Physical, channel: Channel) -> String = "physical"
  route(_ product: Product, channel: Channel::Online) -> String = "online"
  route(_ product: Product::Physical, channel: Channel::Online) -> String = "physical-online"
}

let product: Product = Physical
let channel: Channel = Online
System.print(Engine().route(product, channel: channel))
```

Expected behavior:

```text
physical-online
```

### Design forces and selection

The route set must satisfy coverage and coherence; runtime selection does not infer a business priority between incomparable arms. Use match when the case analysis is local and closed; use typed dispatch for independent operation routes.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Variant-Specific Route | Offering root and Physical case; runtime selection | [variant-specific-route.md](variant-specific-route.md) |
| Intersection Route | Physical × Online; explicit overlap arm | [intersection-route.md](intersection-route.md) |
| Exact-Value Route | Historical fib; verify current syntax before publication | [exact-value-route.md](exact-value-route.md) |
| Visitor Replacement | AST rendering or evaluation across variant pairs | [visitor-replacement.md](visitor-replacement.md) |
| Open Operation | Extend operation over closed domain without altering its representation | [open-operation.md](open-operation.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/dispatch_pricing.telos](../../../../../../../examples/ecom/src/dispatch_pricing.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/dispatch/route-sets.md](../../../../../../../docs/spec/lang/dispatch/route-sets.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: M01, M02.
