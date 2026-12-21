# Product optimization integration: LANG005 and runtime-opt

## Current state — already implemented

LANG005.C1 product virtualization is an existing production mechanism, not an RTO prerequisite.

Current checkpoint/source establish:

- C0–C5 complete;
- positive-arity Data scalar replacement/allocation sinking;
- nested product virtualization;
- exact enum virtualization;
- Tuple/Record generalization;
- `ProductOptimizationMode::Enabled` by default;
- virtual leaves stored in ordinary `Value` frame slots;
- explicit `MaterializationReason` for rejected candidates.

RTO must consume this implementation rather than creating another product optimizer.

## Current materialized pipeline

```text
DataConstructionLoweringSpec
 -> RuntimeDataDescriptor
 -> ProductLayout
 -> ProductStorage
 -> DataObject
 -> Heap
```

Nullary Data already has an immediate singleton representation.

## Current virtual pipeline

```text
resolved product construction
 -> ProductPlanner
 -> ProductOptimizationDecision::Virtualize
 -> scalar leaf Value frame slots
 -> direct virtual projections
 -> rematerialize through canonical product construction only at whole-value boundary
```

## Ecom question

The relevant question is:

> Which Money/Rate/Policy constructions are still materialized, and why?

opt.runtime.ecom-attribution should count `MaterializationReason` by declaration/site.

Likely call-boundary whole-value uses include:

- passing Money to `DiscountPolicy.apply`;
- returning Money from `apply`;
- passing Money to `Money.plus`;
- returning the accumulator Money.

The intraprocedural optimizer cannot be assumed to remove these.

## Runtime-opt order

### 1. Attribute current optimizer decisions

No compiler redesign.

### 2. opt.data.component-field-access-specialization residual component cost

Materialized Data gets one-pass descriptor/slot resolution.

Virtual product projection remains a scalar frame-slot read.

### 3. Call specialization

opt.call.statically-selected-direct-invoke/opt.call.bound-exact-call-fast-path reduce call abstraction cost and prepare later inlining/escape opportunities, but they do not by themselves make the current intraprocedural product optimizer interprocedural.

### 4. opt.data.compact-immutable-values residual compact representation

Only if remaining one-field materialization is still a dominant interpreter cost.

Recommended first residual representation:

```text
ValueTag::CompactDataI32
payload low32  = RuntimeDataDescriptorId
payload high32 = signed i32 component
```

Out-of-range values use normal ProductStorage/DataObject.

### 5. Future optimizing tier

Inlining + interprocedural escape analysis can scalar-replace products across method calls and has a higher ultimate ceiling.

## One canonical materialization boundary

Whether the chosen representation is:

- virtual frame slots;
- compact immediate residual value;
- ProductStorage/DataObject;

semantic Data identity remains descriptor-driven.

Construction logic must not special-case Money.

## opt.heap.ecom-allocation-gc-pressure relationship

Allocation evidence reports:

```text
source constructions
virtualized
materialized by reason
DataObject allocations
host temporary allocations
survivors/GC
```

Only the materialized subset belongs to opt.data.compact-immutable-values/GC analysis.

## Identity

LANG005's governing decisions already permit transparent Data rematerialization/scalar replacement.

Do not reopen Data allocation identity as an RTO design question.

General enum identity/virtualization follows its own existing stricter proof rules.
