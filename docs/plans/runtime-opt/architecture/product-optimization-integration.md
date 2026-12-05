# Product optimization integration: LANG005 and runtime-opt

## Executive correction

The runtime-opt plan originally treated compact `Value` representation for `Money(Int)` as the primary representation optimization.

The repository already contains a stronger, more targeted program:

**LANG005.C1.P2 — Representation-Aware Product Optimizer, Scalar Replacement, and Allocation Sinking.**

For non-escaping `data` values, the preferred optimization is to avoid constructing a runtime aggregate at all.

RTO-009 is therefore a residual/materialization optimization after LANG005 P2, not the first implementation.

## Existing runtime representation

Current materialized data pipeline:

```text
DataConstructionLoweringSpec
 -> get_or_bind_data_descriptor
 -> RuntimeDataDescriptor
 -> ProductLayout
 -> ProductStorage::from_values
 -> DataObject
 -> Heap::alloc
 -> Value::obj
```

Current component projection:

```text
Value::obj
 -> Object::Data
 -> RuntimeDataDescriptor
 -> ProductLayout
 -> component_slots mapping
 -> represented-slot check
 -> ProductStorage::load_component
```

Nullary data already uses `Value::data_singleton`.

## LANG005 P2 target

For a non-escaping product:

```text
source data construction
 -> optimizer proves virtualizable
 -> component values remain scalar frame slots
 -> direct component projections use those slots
 -> no DataObject
 -> no ProductStorage aggregate
 -> materialize only at escape/observable runtime-value boundary
```

This is ideal for Ecom patterns such as temporary `Money` values if the use/escape proof succeeds.

## Pricing optimization opportunities

The expression:

```telos
total = total.plus(apply(Money(...)))
```

contains three conceptually distinct `Money` values:

1. input to `DiscountPolicy.apply`;
2. result of `apply`;
3. result of `total.plus`.

Whether they can remain virtual depends on call boundaries.

### Before inlining/interprocedural optimization

A `Money` passed to an ordinary method call usually escapes the local compiler's intraprocedural use graph, so LANG005 P2 may need to materialize it.

### With direct selected/inlined/native tier

RTO-004/RTO-005 and future RTO-012 can eventually expose more exact call structure, enabling:

- interprocedural scalar propagation;
- inlining;
- escape analysis;
- complete elimination of intermediate Money aggregates.

Therefore representation work should proceed in layers rather than jumping immediately to a new immediate Value tag.

## Recommended order

### Layer 1 — LANG005 P2 intraprocedural virtualization

Implement/complete existing canonical product optimizer.

Measure Ecom.

### Layer 2 — descriptor/component hot-path cleanup

RTO-006 reduces residual cost for materialized products.

### Layer 3 — call specialization

RTO-004/RTO-005 reduce call abstraction cost and create future inlining opportunities.

### Layer 4 — compact materialized representation only if still justified

If many `Money` values still must cross call/escape boundaries and allocation remains dominant, evaluate a compact materialized representation under PERF004.

### Layer 5 — optimizing native tier

Scalar replacement across inlined calls gives the ultimate ceiling.

## Materialization boundary

LANG005 P2's key invariant should remain:

> product values are logical until a runtime Value is required; materialization uses the canonical ProductLayout/ProductStorage boundary.

RTO must not create an alternate construction path that bypasses this canonical boundary for heap values.

A future compact materialized representation should become another representation selected by the canonical descriptor/materialization layer.

## RTO-006 relationship

Direct component projection must support both:

- virtual component slot;
- materialized ProductStorage component.

The compiler should ideally lower through a common semantic component identity and select the physical execution path from the product plan.

## RTO-011 relationship

Allocation counters should distinguish:

- product construction sites eliminated by LANG005 P2;
- remaining materializations;
- short-lived materialized Money values.

This tells us whether compact materialized data remains worth implementing.

## Identity semantics

LANG005 P2 explicitly relies on the governing decision that `data` allocation identity is not observable. RTO should treat that as existing semantic authority rather than reopening the question generically.

General enum identity has different constraints and should not automatically inherit data virtualization rules.

## Acceptance for Ecom product optimization

Before considering a new compact Value representation, require evidence showing:

1. LANG005 P2 is enabled/complete for relevant data;
2. number of virtualized vs materialized Money constructions;
3. remaining Money allocations/order;
4. remaining GC/allocation time;
5. which escapes force materialization.

Only then choose between:

- broader scalar replacement;
- call/inlining work;
- compact materialized representation;
- GC work.
