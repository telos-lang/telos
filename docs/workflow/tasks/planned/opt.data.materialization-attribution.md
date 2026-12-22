---
ticket_code: T0019
---

# opt.data.materialization-attribution — Attribute residual transparent-Data materialization by site and reason

State: **PLANNED**
Rank: **3 of 26**  
Priority: **P0**  
Estimated effort: **S–M**  
Expected benefit: **Enabler / very high leverage**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Build enough instrumentation to answer, for each hot transparent product construction:

> Was this source construction virtualized? If not, which planner rule rejected it? If it was virtualized, where and why was a materialized `Value` later required? How many times did that boundary execute at runtime?

This ticket is measurement infrastructure. It must not change optimization decisions while observing them.

## Critical distinction: planner rejection is not rematerialization

The current `MaterializationReason` in `telos-core/src/compiler/lib/product_opt.rs` describes why a candidate binding is **not virtualized at planning time**.

Current reasons include:

- `OptimizationDisabled`;
- `NoResolvedConstruction`;
- `NotSimpleLocalBinding`;
- `MutableBinding`;
- `CapturedBinding`;
- `ReassignedBinding`;
- `ModuleOrGlobalBinding`;
- `DynamicOrUnprovenConstruction`;
- `ExpandedArguments`;
- `NullaryAlreadyImmediate`;
- `NoProfitableVirtualUse`;
- `MultipleWholeValueUses`;
- `RepeatedLoopWholeUse`;
- `EnumWholeValueObserved`;
- `NativeOptionAlreadySpecialized`;
- `LeafBudgetExceeded`.

That taxonomy must not be overloaded to describe a different event: an already-virtualized product reaching an opaque boundary and being reconstructed.

Introduce a separate attribution concept for **materialization causes**. A provisional shape:

```rust
enum ProductMaterializationCause {
    CallReceiver,
    CallArgument { index: u16 },
    CallResultBoundary,
    Return,
    OpaqueWholeValueUse,
    DynamicOrAnyBoundary,
    CallableCapture,
    EscapingClosureCapture,
    StoreToHeapOrCollection,
    ReflectionOrTypeReification,
    PatternWholeValueObservation,
    RepeatedLoopWholeUse,
    ExplicitFallback,
    OtherConservativeBoundary,
}
```

The exact variants should match real compiler ownership. Do not invent categories the compiler cannot reliably identify.

## Existing optimizer substrate

`product_opt.rs` already provides:

- `VirtualProductKind`;
- `VirtualShapePlan`;
- `VirtualComponentPlan`;
- `ProductUseSummary`;
- `ProductFunctionPlan`;
- `ActiveVirtualProduct`;
- `CandidateBinding`;
- `decide_product_optimization`.

`ProductUseSummary` already records creation loop depth, projection count, exact variant matches, whole-value use loop depths, captured, reassigned, and opaque expansion.

Extend this substrate. Do not build a second AST-only profiler.

## Questions the report must answer

For each constructor/declaration/site:

```text
owner callable/module
source site
product kind / exact semantic identity
flattened leaf count
planner decision
planner rejection reason, if any

static uses:
  projections
  whole-value uses
  creation/use loop depth
  captured/reassigned/expanded

emission:
  virtual leaf allocation
  materialization sites
  cause of each materialization

runtime:
  dynamic ConstructData executions
  DataObject allocations
  ProductStorage constructions
  materialization-site executions
```

For Ecom, report `Money`, `DiscountPolicy`, `Rate`, and `FiscalAmount` separately.

## Identity model

### Product identity

Use semantic constructor/declaration identity already carried by lowering and `VirtualProductKind::Data`. Source names such as `Money` are presentation only.

### Source-site identity

Within one compilation, owner + `SourceRange` is sufficient for diagnostics.

For runtime correlation prefer stable executable location:

```text
stable callable/prototype identity + instruction ip
```

Do not persist raw AST addresses or process-local IDs.

### Avoid artifact schema expansion in the first slice

First try to correlate:

1. compiler report: semantic site -> emitted instruction site;
2. runtime report: prototype/ip -> dynamic execution/allocation counts.

If source-free profiling later needs an embedded evidence side table, make that a separate decision. Do not expand the production artifact format just to make initial profiling convenient.

## Measurement architecture

### Layer A — compile-time planner report

For every candidate and ephemeral product, record:

```text
ProductPlanRecord {
    owner
    source_range
    product_identity
    leaf_count
    decision
    rejection_reason
    use_summary
}
```

This explains why a value never became virtual.

### Layer B — compiler materialization-site report

Whenever codegen turns an `ActiveVirtualProduct` back into a universal `Value`, record:

```text
ProductMaterializationSite {
    owner
    source_range
    product_identity
    cause
    emitted_instruction_site
}
```

Instrument the common materialization helper/path rather than scattering stringly-typed logging around callers.

### Layer C — runtime execution/allocation report

Count dynamic execution of:

- `ConstructData` by executable site/constructor;
- `DataObject` allocation;
- `ProductStorage` construction;
- materialization-site executions where correlation is available.

Keep compile-time site counts and runtime execution counts separate. One source site may compile once and execute millions of times.

## Detailed implementation plan

### Phase A — observe planner decisions without changing them

Add a zero-cost-off reporting hook around `decide_product_optimization` / `ProductFunctionPlan` construction.

Report both:

- `Virtualize(shape)`;
- `Materialize(reason)`.

Include shape leaf count and `ProductUseSummary`.

### Phase B — refine ambiguous use categories

Split only the distinctions needed to decide subsequent work. Highest-value distinctions are:

1. call receiver;
2. call argument;
3. returned value;
4. callable/closure capture;
5. repeated-loop whole-value use;
6. opaque/dynamic expansion.

If these distinctions belong in `ProductUseKind` / summary fields rather than `MaterializationReason`, extend those structures instead of bloating the rejection enum.

### Phase C — instrument actual rematerialization

Find the common codegen path that reconstructs an `ActiveVirtualProduct` from leaf slots.

Pass structured cause information into that path, or establish equivalent context, so attribution is attached to the actual materialization instruction rather than inferred later.

### Phase D — correlate with runtime Data construction

Separate:

- source constructions never virtualized;
- virtual products materialized later;
- nullary/immediate cases;
- static/singleton cases;
- unrelated runtime Data constructions.

For one-field Data also record whether `ProductStorage` uses the inline `[u64; 2]` representation versus heap fallback so storage work is not confused with `DataObject` allocation.

### Phase E — produce canonical Ecom report

Target format:

```text
Money
  source construction sites              N
  planner:
    virtualized                           ...
    rejected:
      CapturedBinding                     ...
      RepeatedLoopWholeUse                ...
      ...
  runtime:
    ConstructData executions              ...
    DataObject allocations                ...
    ProductStorage constructions          ...
    top materialization site/cause        ...
```

Report dynamic counts/orders of magnitude, not only number of static sites.

### Phase F — turn evidence into queue decisions

The report must explicitly route follow-up work:

- call receiver/argument/result boundaries dominate -> prioritize selected activation, exact inlining, virtual callable capability, mutable-local scalarization, and inlined-call scalarization;
- alias/whole-use policy dominates -> prioritize `opt.data.alias-propagation` and `opt.data.lazy-materialization`;
- little residual allocation remains -> narrow/close representation tickets;
- substantial one-field allocation remains after the rank-13 virtualization wave -> reconsider residual representation tickets such as `opt.data.compact-immutable-values`;
- materialized projection dominates -> reconsider `opt.data.component-field-access-specialization`.

## Zero-cost-off requirement

Instrumentation must be compile-time gated or otherwise removed from normal release hot paths.

Do not add hash-map lookups, formatting, or source-name resolution to production execution.

Use the repository's existing discipline:

- instrumented build for deterministic counts;
- default build for wall-clock timing.

## Attribution invariants

### A1 — one planner outcome per candidate

A candidate has one planning decision. Later rematerializations are separate events and may occur multiple times.

### A2 — static count is not dynamic count

Never present number of source sites as number of allocations.

### A3 — nullary Data is not a failure

Nullary Data is already immediate/singleton. Keep it out of positive-arity allocation conclusions.

### A4 — generic product instrumentation remains filterable

The infrastructure may cover Data/Tuple/Record/Variant, but reports must be separable by exact product kind and identity.

### A5 — profiling cannot perturb planning

Do not introduce allocations/frame pressure into ordinary compiler data structures in a way that changes the optimizer's own profitability decisions.

## Verification

### Planner unit cases

Cover:

- mutable binding;
- captured binding;
- repeated-loop whole use;
- multiple whole uses;
- projection-only virtual Data;
- nested product;
- leaf-budget rejection.

### Materialization-cause fixtures

Add fixtures for a product:

- used as call receiver;
- used as ordinary call argument;
- returned;
- captured by callable/closure;
- stored dynamically;
- projected only.

Verify the emitted cause for each.

### Runtime reconciliation fixture

Use a deliberately simple known-iteration loop and assert, subject to documented exceptions:

```text
materialization-site dynamic count
== ConstructData count for that site
== DataObject allocation count
```

### Negative evidence

Include at least one product that stays virtual and allocates zero objects. The profiler must prove successful optimization as well as failure.

## Deliverables

1. refined use/rejection taxonomy where necessary;
2. compile-time product-plan report;
3. materialization-site report;
4. runtime correlation counters;
5. Ecom attribution evidence under `docs/workflow/plans/optimization/data/evaluation/analysis/` or `evidence/`;
6. explicit recommendation for the proof/call/virtualization wave and the residual representation/ABI queue.

## Non-goals

- alias propagation;
- changing planner thresholds;
- interprocedural escape analysis;
- compact Data representation;
- optimizing `ConstructData`;
- wall-clock timing in instrumented builds;
- using source type names as authority.

## Start/finish gate

This ticket precedes new Data representation work.

It is complete when a hot runtime Data allocation can be traced to the exact compiler planning/materialization boundary that caused it, without inference from aggregate totals.

## Live source reconciliation — 2026-12-21

Lifecycle **PLANNED**. MaterializationReason describes planner rejection. The virtual materialization emitter exists, but its existence does not attribute runtime reconstruction causes. Keep the proposed cause taxonomy separate.

Source anchors: `telos-core/src/compiler/lib/product_opt.rs::MaterializationReason, emit_virtual_materialization`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
