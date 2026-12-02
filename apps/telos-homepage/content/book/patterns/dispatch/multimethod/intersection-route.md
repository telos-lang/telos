# Intersection Route

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Make overlapping runtime dispatch cases explicit instead of relying on arbitrary declaration order.

## Scenario

Physical goods sold online match two narrower routes and require a dedicated overlap arm.

## Design and breakdown

Engine declares a root route, two axis-specific routes and a route for their intersection. A root-typed input can select the intersection.

### Two-dimensional route resolution

![Two-dimensional route resolution](diagrams/route-resolution-space.diagram.svg)

Explore four argument combinations from the commerce route set. Each authored case displays applicability and the most specific expected implementation. This is not a runtime execution receipt.

### Missing intersection route creates ambiguity

![Missing intersection route creates ambiguity](diagrams/route-ambiguity-space.diagram.svg)

Illustrative counterfactual with the intersection arm removed: neither applicable specialized route dominates the other for Physical / Online. The general route is dominated. No arbitrary tie-break is represented.

## Complete source

File: [main.telos](examples/intersection-route/main.telos). Standalone loose-source example; requires the compatible Universe.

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

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/dispatch/multimethod/examples/intersection-route/main.telos
```

Expected output (not observed execution):

```text
physical-online
```

## Guarantees and obligations

The route set must satisfy coverage and coherence; runtime selection does not infer a business priority between incomparable arms.

## Alternatives and trade-offs

Use match when the case analysis is local and closed; use typed dispatch for independent operation routes.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/dispatch/route-sets.md)
- [Related repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
