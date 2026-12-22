---
ticket_code: T0150
---

# opt.data.materialized-nested-flattening — Flatten nested transparent products inside one materialized backing store

State: **PLANNED / NOT AUTHORIZED**  
Rank: **18 of 26**  
Priority: **P2**  
Estimated effort: **L–XL**  
Expected benefit: **Very high memory/locality win in nested value graphs**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Extend the existing recursive virtual-product flattening principle to **materialized** Data/Tuple/Record storage so nested transparent products can occupy one flat backing word region rather than one heap object per nested product.

Materialize a nested subproduct only when an operation actually requires that subproduct as a universal whole `Value`.

## Semantic authority

Accepted transparent-product semantics permit nested fixed products to be flattened as an implementation detail. Backing allocation identity is not observable.

This ticket must preserve:

- nominal Data identity;
- structural Tuple/Record identity;
- exact generic/phantom type information;
- logical nesting and labels;
- evaluation order;
- equality/hash/`===`;
- reflection;
- pattern matching;
- represented storage behavior.

Physical flattening must never erase logical product boundaries.

## Current limitation

Virtual shapes already recursively flatten nested Data/Tuple/Record into leaves.

Materialized `ProductStorage` has only scalar/universal slot representations and stores a nested product as a logical `Value` when no specialized representation applies.

Therefore a materialized structure such as:

```telos
data DiscountPolicy(
  basisPoints: Int,
  minimum: Money,
)
```

can still contain a `Value` pointing to a separately materialized `Money`.

## Target

Physical backing:

```text
DiscountPolicy flat words
    basisPoints
    minimum.minorUnits
```

Logical metadata:

```text
component 0 -> leaf/range for basisPoints
component 1 -> nested Money node
                 component 0 -> leaf/range for minorUnits
```

Direct chained projection:

```telos
policy.minimum.minorUnits
```

should load the flattened leaf without first allocating `Money`.

Whole nested observation:

```telos
consume(policy.minimum)
```

may materialize the nested `Money` at that boundary.

## Representation model

Keep physical backing flat. Do not recursively embed independent `ProductStorage` objects.

Extend logical layout metadata with a tree/view over flat leaf ranges, conceptually:

```rust
enum LogicalProductComponent {
    Leaf {
        physical_offset: u32,
        repr: ProductSlotRepr,
    },
    Nested {
        shape: ProductShapeId,
        leaf_start: u32,
        leaf_count: u16,
        exact_type_recipe: Option<...>,
    },
}
```

The actual representation should maximize interning and avoid per-instance metadata.

## Descriptor ownership

Logical nesting metadata belongs to interned product layout/shape descriptors, not each value.

Per-instance storage should contain only physical words plus the minimal interned descriptor/layout identity already required.

## Projection

Support two modes:

```text
nested leaf projection
    -> direct load from outer flat storage

whole nested product projection
    -> return virtual/view form when compiler/runtime consumer supports it
    -> otherwise materialize canonical nested product
```

A runtime-only view must not become an observable new object category.

## GC

Flatten the GC map with the physical words.

For every nested logical component, all reference-bearing leaves contribute their physical word offsets to the outer precise trace map.

Do not trace logical nested nodes separately when no nested object exists.

## Equality and hashing

Structural comparison/hash should walk logical product structure while reading flat leaves.

Do not materialize every nested product merely to compare/hash if canonical semantics can be implemented directly over the flattened representation.

However, overridable/dynamic user behavior remains a semantic boundary unless separate proof authorizes bypass.

## Reflection

Reflection must reconstruct the exact logical nested product model, not expose a flat list of physical leaves.

If an API asks for a nested component as a first-class `Value`, materialize or produce an equivalent canonical value at that boundary.

## Interaction with virtual scalarization

Virtual flattening remains stronger: if the whole outer product does not escape, no backing store should exist at all.

This ticket optimizes the **residual materialized case** and should be evaluated only after the rank-13 re-profile.

## Interaction with collections

`opt.data.typed-collection-layout` should reuse the same flattened element-layout metadata. Do not invent a separate nested-flattening model for collections.

## Telemetry

Record:

```text
nested_materialized.products
nested_materialized.flattened_nodes
nested_materialized.objects_avoided
nested_materialized.words
nested_materialized.whole_subproduct_materializations
nested_materialized.direct_leaf_projections
nested_materialized.gc_edges
```

## Canonical workload shapes

Evaluate at least:

- `DiscountPolicy(Int, Money)`;
- quote-like products containing several Money values;
- mixed Data/Tuple/Record nesting;
- nested products containing reference-bearing Values;
- generic/phantom nested Data;
- represented components.

## Acceptance

- nested logical semantics and exact type/reflection remain identical;
- direct nested leaf projection requires no nested object;
- eligible nested materialized graphs allocate fewer guest objects;
- outer GC tracing remains precise;
- equality/hash/`===` parity holds across flattened and canonical forced representations;
- source-free artifact execution reconstructs the same logical layout.

## Non-goals

- arbitrary class field flattening;
- mutable object embedding;
- typed collection specialization itself;
- SoA transformation;
- whole-program escape analysis.

## Finish gate

Close when one interned logical-layout model can describe nested products over one flat backing store, eliminates nested guest objects on representative workloads, and preserves every representation-independent semantic surface.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::VirtualShapePlan::subshape_for_path describes virtual nested products. heap/data.rs::DataObject and heap/record.rs::RecordObject remain materialized payload owners.

Virtual shape traversal does not establish one backing store for nested materialized products. Descriptor, identity, GC and reflection design remain planned. No tests or builds were run for this review.
