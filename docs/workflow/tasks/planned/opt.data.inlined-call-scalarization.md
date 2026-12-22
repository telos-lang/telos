---
ticket_code: T0026
---

# opt.data.inlined-call-scalarization — Carry virtual product structure through inlined call regions

State: **PLANNED / NOT AUTHORIZED**  
Rank: **13 of 26**  
Priority: **P0–P1**  
Estimated effort: **L–XL**  
Expected benefit: **Very high / primary compiler-level Data target**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Make exact-call inlining and LANG005 product virtualization compose into one continuous representation domain.

After this ticket, an exact transparent product should be able to flow:

```text
caller construction
 -> caller alias
 -> inlined receiver/argument
 -> callee projection
 -> callee arithmetic/control flow
 -> fresh/forwarded product result
 -> caller projection/alias
```

without ever becoming a heap `DataObject` unless an actual semantic representation boundary requires one.

This is the central compiler objective of the first `evaluate-data-opt` wave.

## Desired Ecom end state

For the pricing loop, the ideal optimized execution is morally:

```text
policy.basisPoints        = 1000
policy.minimum.minorUnits = 0
total_minor               = 0

loop:
    input_minor = 1000 + index % 10 * 10

    if input_minor < 0:
        discounted_minor = input_minor
    else:
        discounted_minor =
            input_minor - (input_minor * 1000) ~/ 10000

    total_minor += discounted_minor

result = Money(total_minor)    # only if an observing boundary requires Money
```

The loop should not need:

- `Money` heap allocation;
- `DiscountPolicy` heap allocation;
- `FamilyObject` allocation for `apply` when `opt.call.virtual-callable-capability` applies;
- `GetDataComponent` for values already represented as leaves;
- repeated exact method dispatch for tiny inlined bodies.

## Dependencies

Required foundations:

- `opt.proof.optimization-facts`;
- `opt.call.statically-selected-direct-invoke` as canonical fallback;
- `opt.call.exact-inline`;
- existing LANG005 virtual product optimizer.

Required for the full Ecom acceptance target:

- `opt.call.virtual-callable-capability` for the Ecom `&policy.apply(_)` boundary;
- `opt.data.mutable-local-scalarization` so the reassigned `total: Money` accumulator can remain leaf-resident across loop iterations;
- `opt.data.alias-propagation` so callee/caller aliases do not rematerialize;
- `opt.data.lazy-materialization` so isolated opaque uses do not poison the whole region;
- `opt.data.cfg-product-joins` for reusable same-shape branch/result joins where a dedicated inline-only join is insufficient.

A stable direct-call slice may start before every representation extension is complete, but this ticket must not claim the canonical pricing-loop structural target until mutable-product reassignment is supported. The **post-wave re-profile gate after rank 13** evaluates the integrated region.

## Current architectural gap

LANG005 currently plans virtual products inside one compiled body.

Active products are represented by `ActiveVirtualProduct` and leaf frame slots. Direct projections can load leaves, while a whole local read calls `emit_virtual_materialization`.

`opt.call.exact-inline` can inline a callee body, but simply splicing ordinary value-oriented code is insufficient:

- receiver and product arguments may already be virtual in the caller;
- ordinary callee parameter lowering expects a universal `Value`;
- a callee may construct and return a fresh transparent product;
- branch returns may forward different product values of the same shape;
- caller continuation may only project the result;
- guarded inline fallback may produce a materialized result.

Without an explicit bridge, inlining can still force:

```text
virtual caller product
 -> materialize for argument
 -> inline body
 -> construct result Data
 -> immediately project result
```

which removes dispatch but misses the larger value-representation win.

## Architectural principle: virtual values cross inline boundaries

An inline call boundary is a compiler boundary, not a language-semantic materialization boundary.

Represent inline receiver/arguments/results through a value abstraction:

```rust
enum InlineValueRef {
    Scalar(ValueSource),
    VirtualProduct(VirtualProductRef),
    Materialized(ValueSource),
}
```

or an equivalent typed destination/source model.

`opt.data.alias-propagation`'s `VirtualProductRef` should be reusable here so product aliases and inline parameters use one representation.

## Do not clone AST and hope the existing planner discovers everything

A naive implementation could splice callee AST into the caller and rerun `ProductPlanner` over a synthetic tree.

That creates difficult problems:

- `BindingId` collisions/ownership;
- source-range collisions;
- semantic lowering maps keyed by original ranges;
- call-site specialization ownership;
- debug/source provenance;
- exponential AST cloning;
- source-free body availability.

Prefer explicit inline binding/value environments and callee summaries.

## Inline product-use summaries

Before inlining a callable, summarize how each parameter/receiver is used.

Conceptual classification:

```rust
enum ProductParameterUse {
    Unused,
    ProjectionOnly { paths: Box<[ComponentPath]> },
    Forwarded,
    ProjectionAndForwarded { paths: Box<[ComponentPath]> },
    OpaqueWholeValue,
    Stored,
    Captured,
    MutatedOrReassigned,
}
```

Result classification:

```rust
enum ProductResultSummary {
    Scalar,
    FreshTransparentProduct { shape: VirtualShapePlan },
    ArgumentForward { parameter: u16 },
    ReceiverForward,
    Projection { parameter: u16, path: ComponentPath },
    BranchJoin { shape: VirtualShapePlan },
    Opaque,
}
```

These summaries are optimizer products, not semantic authority. Shapes/identities inside them must come from `opt.proof.optimization-facts`/LANG005 lowering.

## Receiver propagation

### Materialized receiver

Ordinary inline parameter mapping.

### Virtual transparent receiver

Bind callee `self` to the caller's `VirtualProductRef`.

Then a callee component read such as:

```telos
minorUnits
```

must compile to the caller leaf load, not:

```text
ConstructData receiver
GetDataComponent
```

### Receiver type recovery

Exact semantic type remains available from the virtual product shape/type recipe. Any operation needing reflection/dynamic type materializes only at that operation.

## Argument propagation

### Existing virtual local argument

Pass its `VirtualProductRef` directly into the inline environment.

### Direct constructor argument

For:

```telos
apply(Money(expr))
```

if the inline parameter can remain virtual, compile `expr` directly as the `Money` leaf rather than construct a temporary Money object.

### Nested product argument

Flatten according to `VirtualShapePlan` subject to the existing leaf budget/cost model.

### Opaque use inside callee

Delegate to `opt.data.lazy-materialization`: materialize at the opaque use, not at call entry.

## Callee local products

Run the callee's product plan in the inline instance.

Map:

```text
(inline_instance_id, callee BindingId)
  -> caller VirtualProductRef / scalar local / materialized local
```

Fresh product locals inside the callee use caller frame slots but retain their own semantic binding identity.

`opt.data.alias-propagation` aliases inside the callee should point to these same virtual products.

## Product-valued return representation

`opt.call.exact-inline`'s inline result destination must become representation-aware.

Conceptual destination:

```rust
enum InlineResultDestination {
    StackValue,
    ScalarSlot(u16),
    VirtualProductSlots {
        storage: VirtualProductStorageId,
        shape: VirtualShapePlan,
    },
}
```

### Fresh product return

```telos
Money(minorUnits + other.minorUnits)
```

When caller accepts a virtual result, compile the constructor arguments directly into result leaf slots; emit no `ConstructData`.

### Forwarded receiver/argument

```telos
if invalid { return amount }
```

Forward the existing `VirtualProductRef` where control-flow representation permits.

### Caller immediately projects

For:

```telos
foo(...).minorUnits
```

the result may be ephemeral: compute the relevant result leaf and feed the projection without reserving a persistent product binding.

## Branch joins of product results

`DiscountPolicy.apply` is important because different branches may return:

- the original `amount`;
- a freshly constructed `Money`.

Both have the same exact Money shape.

Support a virtual product join by allocating one result leaf region and making each returning branch write the same logical leaves:

```text
branch A: copy/alias amount.minorUnits -> result leaf
branch B: compute discounted minorUnits -> result leaf
join: VirtualProductRef(result leaf, Money shape)
```

For multi-leaf products, every branch must establish every leaf before the join.

Do not treat equal static type alone as proof that physical shapes/semantic exact types agree; consume exact product facts.

## Conditional forwarding optimization

When one branch forwards an existing virtual product and another constructs the same shape, avoid materializing the forwarded branch just to unify representation.

Prefer leaf-level join/copy.

Where the forwarded storage already dominates the caller continuation and aliasing is legal, the planner may avoid a copy only if both control paths can name one representation safely. Simpler first implementation may write into dedicated result leaf slots.

## Guarded inline fallback representation bridge

Current-world inlining or virtual live Family inlining may need:

```text
guard
  hit  -> virtual inline result
  miss -> `opt.call.statically-selected-direct-invoke` / live activation -> materialized Value result
```

The two paths must join in one representation.

Two legal bridge strategies:

### Bridge A — virtualize the fallback result

If exact result product identity/shape is proven:

1. receive materialized fallback result;
2. project its logical components through canonical Data access;
3. write result leaves;
4. continue with `VirtualProductRef`.

This keeps the caller continuation virtual at the cost of projections only on rare guard misses.

### Bridge B — materialize the fast result

If the caller immediately requires a universal `Value`, materialize the fast result and join as ordinary Values.

Choose based on the caller continuation, not globally.

Never inspect raw Data storage words on the fallback bridge when represented components require canonical projection behavior.

## Calls nested inside the inline body

Nested calls are classified independently.

- exact tiny call -> may recursively inline within depth/code budget;
- selected non-inlined call -> `opt.call.statically-selected-direct-invoke`;
- dynamic/opaque call receiving product -> `opt.data.lazy-materialization` boundary;
- callable capability acquisition -> `opt.call.virtual-callable-capability`;
- constructor/projection -> normal LANG005 product machinery.

Do not make one unsupported nested call force every surrounding product to materialize at inline entry.

## Interaction with loops

An inline body inside a caller loop must retain caller loop-depth information.

Product profitability/materialization summaries should use **effective caller loop depth**, not the callee's source-local depth in isolation.

Example:

```text
priceBatch loop depth 1
  inline Money.plus source depth 0
```

the inlined operations execute at effective depth 1.

This matters for:

- materialization cost estimates;
- repeated whole-value use;
- code-size/hotness decisions;
- lazy cache planning.

## Leaf budget and frame pressure

Current `MAX_VIRTUAL_PRODUCT_LEAVES` is 8 per virtual shape.

Inlining can cause many products to be live simultaneously even when each is individually small.

Add a caller-region budget based on:

```text
total simultaneously live virtual leaves
additional scalar locals
materialization cache slots
inline result slots
```

Do not simply raise `MAX_VIRTUAL_PRODUCT_LEAVES` to make Ecom pass.

Prefer liveness-based slot reuse and short ephemeral products.

## Source/debug provenance

Virtualized inline operations still originate in the callee.

Preserve:

- inline callable identity;
- callee source ranges for arithmetic/projections/branches;
- caller call-site chain;
- materialization attribution cause/site.

Exact-inline origin metadata should therefore be attached to product operations too.

## Exact type and generic specialization

Virtual products crossing inline boundaries must retain enough exact type authority to materialize later.

For generic Data:

```text
semantic constructor identity
+ call-site specialization / runtime type environment recipe
+ product shape/layout recipe
```

must remain available.

Do not erase phantom type arguments because no payload leaf represents them.

## Represented storage

Virtual leaves represent logical component values, not necessarily final physical product words.

Therefore:

- leaf-to-leaf inline propagation is safe when semantic component values are proven;
- final materialization uses canonical representation initialization;
- materialized fallback result decomposition uses canonical component projection;
- no inline optimization assumes `logical component == raw storage word` without representation proof.

## Value semantics

Fast virtual and fallback materialized paths must agree for:

- exact type;
- reflection;
- `===`;
- `==`;
- hash;
- pattern matching;
- generic specialization;
- represented components.

Allocation identity is never part of Data semantics.

## Detailed implementation sequence

### Phase A — define inline value environment

Extend `opt.call.exact-inline` with representation-aware receiver/parameter bindings.

First support a virtual receiver with projection-only callee use.

### Phase B — virtual product arguments

Pass existing virtual Data/Tuple/Record into inlined parameters without materialization.

Add direct-constructor-to-inline-parameter lowering.

### Phase C — fresh virtual product result

Support a callee returning one freshly constructed transparent product on a single path.

Caller may bind/project result without `ConstructData`.

### Phase D — forwarded result

Support receiver/argument forwarding with no materialization.

### Phase E — product branch join

Support same-shape branch returns, including `DiscountPolicy.apply`.

### Phase F — virtual-callable integration

Inline invocation through a virtual exact live Family when authority/guard permits.

### Phase G — lazy opaque boundaries

Use `opt.data.lazy-materialization` for nested opaque calls instead of materializing at inline entry.

### Phase H — guarded fallback bridge

On guard miss, use `opt.call.statically-selected-direct-invoke`/live Family fallback and decompose exact materialized results into virtual leaves when the caller continuation wants virtual representation.

### Phase I — liveness/slot reuse

Reduce caller frame growth caused by inlined leaf/result regions.

### Phase J — mandatory Ecom re-profile

Stop implementation sequencing after this integrated first wave and remeasure before starting residual representation/ABI work.

## Required Ecom fixtures

### `Money.plus`

Input:

```text
virtual self: Money(Int leaf)
virtual other: Money(Int leaf)
```

Expected inline:

```text
result leaf = self.minorUnits + other.minorUnits
```

No Money construction/projection.

### `DiscountPolicy.apply`

Input:

```text
virtual self: DiscountPolicy(
  basisPoints Int leaf,
  minimum -> Money -> Int leaf
)
virtual amount: Money(Int leaf)
```

Expected:

- all component reads become leaf reads;
- early return can forward/copy `amount` leaf;
- discounted branch writes same Money result shape;
- no loop-time Money object needed.

### `Rate.apply`

Input:

```text
virtual Rate(numerator Int, denominator Int)
value Int
```

Expected:

- numerator/denominator leaf reads;
- arithmetic goes directly into RIF lanes;
- scalar Int result;
- no Rate materialization.

### `FiscalAmount.scaled` / similar nested value method

Use as a mixed product-result fixture if current Ecom source exercises it.

## Telemetry contract

Report by exact callable/site:

```text
inline_product.virtual_receiver
inline_product.virtual_argument
inline_product.direct_constructor_argument
inline_product.virtual_result
inline_product.forwarded_result
inline_product.branch_join
inline_product.fallback_decomposition
inline_product.materialization_boundary
inline_product.leaf_loads
inline_product.peak_live_leaves
```

Correlate with runtime:

```text
ConstructData
DataObject allocation
ProductStorage construction
GetDataComponent
Invoke / selected activation
Family allocation
retired GetLocal/SetLocal/Pop/scratch
```

## Structural acceptance

For the fully eligible pricing loop, target:

```text
loop-time Money ConstructData       = 0
loop-time Money DataObject alloc    = 0
loop-time Money GetDataComponent    = 0
Money.plus invoke                   = 0
DiscountPolicy.apply invoke         = 0 on inline hit
apply Family allocation             = 0 when virtual-callable capability applies
arithmetic                          = scalar/RIF operations
```

Residual materialization is acceptable only at a real observing boundary such as returning the final Money to a caller that needs a universal `Value`.

## Mandatory post-rank-13 re-profile

This is a **hard planning gate**.

After the integrated first wave, rerun matched instrumented and release Ecom workloads.

Collect at minimum:

| Metric | Why |
|---|---|
| `ConstructData` by constructor/site | residual materialization |
| `DataObject` allocations | heap allocation outcome |
| `ProductStorage` constructions | residual storage work |
| `GetDataComponent` / `GetDataProductSlot` | residual projection |
| Family allocations/invocations | callable-boundary residue |
| selected activation / invoke counts | call residue |
| RIF hit/miss | exposed scalar arithmetic |
| retired local/scratch opcodes | interpreter traffic |
| peak frame/local slots | inlining/virtualization cost |
| matched wall-clock | net effect |

Then rerank:

- projection remains dominant -> promote `opt.data.component-field-access-specialization`;
- one-field Data allocation remains large -> reconsider `opt.data.compact-immutable-values`;
- non-inlined exact calls dominate -> promote `opt.call.unboxed-product-abi`;
- service/safepoint cost dominates -> prioritize runtime ticket;
- numeric guards dominate -> revisit numeric-range proof;
- Data allocation/projection largely disappears -> explicitly deprioritize residual representation tickets.

Do not automatically proceed to the residual queue merely because it was pre-ranked before the new profile.

## Correctness matrix

- virtual receiver projection;
- virtual argument projection;
- direct constructor argument;
- nested product argument;
- fresh product result;
- receiver-forward result;
- argument-forward result;
- branch join of same shape;
- branch disagreement -> fallback;
- generic/phantom Data;
- represented component;
- nested opaque call -> lazy materialization;
- stable exact inline;
- guarded inline hit;
- guarded inline miss -> materialized result decomposition;
- alias inside inline body;
- caller alias of inline result;
- loop-effective depth;
- recursive inline rejection;
- exact type/reflection/equality/hash/`===` parity;
- forced GC;
- source-free artifact execution;
- traceback/inline provenance.

## Performance acceptance

Structural elimination is the first acceptance criterion.

Then require matched release evidence showing no material regression from:

- frame growth;
- code-size/instruction-cache growth;
- extra guard branches;
- leaf copy traffic;
- fallback bridge overhead.

One microbenchmark win is insufficient if pricing/fiscal workloads regress.

## Failure modes

- inliner materializes product parameters before entering the body;
- caller/callee `BindingId` collisions;
- fresh product result constructed only to be projected;
- branch forward result materialized to unify with fresh result;
- guarded miss forces fast path materialization unnecessarily;
- fallback decomposition bypasses represented component semantics;
- phantom/generic exact type information lost;
- inline loop depth treated as source depth 0 and cost model misclassifies it;
- leaf/live-local explosion offsets allocation savings;
- alias/materialization caches duplicated per inline binding;
- source ranges/provenance collapse to caller call site only.

## Non-goals

- universal interprocedural unboxed ABI for non-inlined calls (`opt.call.unboxed-product-abi`);
- arbitrary escape analysis across the whole program;
- mutable class scalar replacement;
- general SSA optimizer replacement;
- representation-specific `Money` optimization;
- typed collection packing;
- eliminating canonical fallback paths.

## Start/finish gate

Start after the stable exact-inline lane exists. Integrate virtual-callable, alias, mutable-local, lazy-materialization, and CFG-join capabilities incrementally.

The ticket closes only when transparent product receiver/arguments/results can remain virtual through an exact inline region, the reassigned Ecom `total: Money` accumulator can remain leaf-resident through the hot loop, Ecom's targeted loops demonstrate the expected structural elimination, and the mandatory post-rank-13 profile has been captured and used to rerank the residual queue.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/compiler/lib/product_opt.rs::VirtualShapePlan and ProductPlanner implement local virtual product planning. compiler/inliner.rs covers sacred selectors only.

Cross-inline-boundary virtual receiver/argument propagation depends on general exact inlining and its authority. No general scalarization across calls is established. No tests or builds were run for this review.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
