---
ticket_code: T0145
---

# opt.data.mutable-local-scalarization — Keep reassigned transparent-product locals in leaf form

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** compiler/lib/product_opt.rs::decide_product_optimization rejects reassigned bindings.

**Remaining** Exercise loop-carried reassignments, overlapping leaf updates and whole-value escape. Compare canonical binding replacement and exact observable values before enabling leaf updates.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **9 of 26**  
Priority: **P0–P1**  
Estimated effort: **M–L**  
Expected benefit: **Very high in loop-carried product workloads**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Extend the existing LANG005 virtual-product machinery from immutable one-assignment bindings to **mutable bindings whose values remain transparent immutable products**.

The product itself is not mutated. The lexical binding is reassigned from one immutable value to another. Where every assigned value has the same proven transparent product identity/shape, keep stable compiler-owned leaf slots and update those leaves instead of materializing a whole product on every assignment.

Canonical Ecom target:

```telos
let mut total = Money(0)
while index < count {
  total = total.plus(discounted)
}
```

should be representable as:

```text
total.minorUnits -> leaf slot N

entry:
    N = 0

loop:
    N = scalar_add(N, discounted_minor)
```

with no loop-time `Money` construction solely because `total` is reassigned.

## Verified current blocker

`telos-core/src/compiler/lib/product_opt.rs::decide_product_optimization` currently rejects both:

```text
MutableBinding
ReassignedBinding
```

before virtual-product profitability is considered.

This directly blocks the `total_minor` end state already required by `opt.data.inlined-call-scalarization`. LANG005 P3 also explicitly recorded mutable virtual product locals as deferred scope.

## Semantic basis

This ticket is legal only for transparent identity-free value products:

- Data;
- Tuple;
- Record;
- later other product kinds only when their value semantics authorize the same transformation.

A mutable binding does **not** make a Data value mutable. Rebinding:

```telos
x = Money(next)
```

denotes replacement of the binding's value, not mutation of the old `Money` allocation.

Do not generalize this ticket to identity-bearing class instances.

## Representation model

Use stable leaf storage for the binding:

```rust
VirtualMutableProduct {
    binding: BindingId,
    shape: VirtualShapePlan,
    leaves: VirtualProductStorageId,
}
```

Every assignment must establish every logical leaf before the new value becomes visible.

For nested transparent products, reuse the existing flattened virtual shape tree.

## Assignment correctness

Do not overwrite destination leaves while evaluating a right-hand side that may observe the old binding.

For:

```telos
rate = Rate(compute(rate), other(rate))
```

the legal lowering is:

```text
tmp0 = compute(old_rate_leaves)
tmp1 = other(old_rate_leaves)
commit rate.leaf0 = tmp0
commit rate.leaf1 = tmp1
```

not an overwrite-as-you-go sequence.

The implementation must preserve:

- source evaluation order;
- exception/failure timing;
- old-value visibility during RHS evaluation;
- exact generic/phantom Data identity;
- represented-component initialization at later materialization;
- GC rooting for Value leaves and temporaries.

## Control-flow scope

First slice:

- initialization followed by straight-line reassignment;
- loop-carried reassignment where one stable leaf region dominates the loop;
- same-shape assignments in ordinary branches.

Defer arbitrary differing incoming product identities to `opt.data.cfg-product-joins`.

## Interaction with exact inlining

This ticket is a prerequisite for the strongest rank-13 Ecom outcome.

When `Money.plus` or another exact product method is inlined, a product-valued result may write directly into the destination binding's leaf region when alias/RHS overlap is safe.

The target is:

```text
inline result leaves
    -> mutable destination leaves
```

not:

```text
inline result
    -> ConstructData
    -> SetLocal
    -> GetDataComponent on next iteration
```

## Interaction with aliases and lazy materialization

- immutable aliases may refer to the current virtual storage only where lexical semantics prove they observe the intended value, not subsequent reassignments;
- an alias that semantically snapshots the pre-assignment value must receive independent leaves or a materialized value as required;
- cached materialization belongs to a particular semantic product version and must be invalidated when the binding is reassigned;
- never reuse a materialization cache across two different assigned values merely because the binding name is the same.

## Planner changes

Replace blanket `mutable` / `reassigned` rejection with a narrower classification:

```text
identity-bearing mutation                    -> reject
transparent product, incompatible assignment -> reject
transparent product, escaping storage        -> reject/materialize
transparent product, same-shape rebind        -> candidate
```

Track assignment sites, assigned shape identity, loop depth, alias snapshot requirements, whole-value boundaries, and required temporaries.

## Cost model

Consider:

- leaf count;
- assignment frequency;
- loop multiplication;
- RHS temporary count;
- frame pressure;
- materialization frequency after each assignment;
- whether the next operation immediately projects/inlines the product.

Do not scalarize a large reassigned product if leaf-copy/frame traffic clearly exceeds residual materialization cost.

## Telemetry

Add counters/reporting for:

```text
mutable_product.candidates
mutable_product.virtualized
mutable_product.assignments
mutable_product.loop_assignments
mutable_product.leaf_commits
mutable_product.materialization_cache_invalidations
mutable_product.rejected.<reason>
mutable_product.peak_live_temporaries
```

## Acceptance evidence

For the eligible Ecom pricing loop after exact-inline integration:

```text
loop-time Money ConstructData(total)       = 0
loop-time Money DataObject alloc(total)    = 0
loop-time Money GetDataComponent(total)    = 0
total.minorUnits                           = stable virtual leaf
```

Required differential fixtures:

- one-leaf reassignment;
- multi-leaf reassignment;
- RHS reads old binding;
- branch assignment;
- loop zero/one/many iterations;
- nested Data/Tuple/Record;
- incompatible shape fallback;
- generic/phantom Data;
- represented components;
- alias snapshot before reassignment;
- whole-value observation after reassignment;
- forced GC.

## Non-goals

- mutable identity-bearing object scalar replacement;
- general memory SSA;
- arbitrary heap field scalar replacement;
- full CFG product phi construction;
- captured mutable virtual products;
- unboxed non-inlined call ABI.

## Finish gate

Close only when the production planner can safely virtualize eligible reassigned transparent-product locals and the canonical Ecom accumulator demonstrates loop-carried leaf execution without product materialization.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
