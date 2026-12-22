---
ticket_code: T0072
---

# opt.data.component-field-access-specialization — Remove redundant work from existing Data component projection

Priority: **P1**  
State: **OPEN**
Primary workloads: pricing and fiscal.  
Depends on: opt.runtime.ecom-attribution.  
Canonical owner: LANG005 Data/ProductStorage runtime.

2026-12-06 reconciliation: [rank 3](../../logs/planning/optimization/program/evidence/post-weave/rank-03-opt.data.component-field-access-specialization-slice-a.md) verifies Slice A's one-pass materialized projection bounds. Slice B should proceed only if fresh Ecom/materialized-read measurements show meaningful remaining cost; no such decision is recorded, so the parent ticket remains open.

## Problem

Telos already has direct Data execution:

- `ConstructData`;
- `LoadDataSingleton`;
- `GetDataComponent`;
- `GetDataProductSlot`.

Ordinary Data component reads therefore do **not** need a new field-dispatch optimization.

The current `GetDataComponent` handler can, however, perform duplicated work:

```text
opcode handler:
  classify receiver as Object::Data
  read descriptor
  read storage layout
  inspect represented_slots
  maybe start represented read

fallback helper:
  classify receiver again
  look up descriptor again
  look up ProductLayout
  map declaration component -> product slot again
  ProductStorage::load_component
```

This repeated descriptor/layout/mapping work is multiplied across `Money`, `DiscountPolicy` and `Rate` arithmetic.

LANG005 product virtualization can eliminate some component reads entirely; opt.data.component-field-access-specialization only optimizes the residual materialized path.

## Recommended solution — normative

Implement in two strictly ordered slices.

### Slice A — one-pass materialized Data projection, no schema change

Refactor Data access around one internal resolver:

```rust
struct ResolvedDataSlot {
    descriptor: RuntimeDataDescriptorId,
    layout: ProductLayoutId,
    product_slot: u32,
    represented: Option<(RuntimeRepresentationId, RuntimeTypeRef)>,
}
```

Exact fields can differ.

Add a helper conceptually like:

```rust
resolve_data_component_slot(receiver, logical_component)
    -> Result<(DataObjectRef/View, ResolvedDataSlot), RuntimeError>
```

The opcode then:

1. classifies the receiver once;
2. resolves descriptor/component slot once;
3. if represented, starts the existing represented `Rep.read` path;
4. otherwise loads directly from the already-resolved `ProductStorage`.

`get_data_component` / `get_data_product_slot` should reuse this resolver or become thin wrappers.

Do not add a new bytecode in Slice A.

### Slice B — prepared exact component accessor, only if opt.runtime.ecom-attribution shows registry/mapping cost remains material

For compiler-proven exact Data component sites add an executable prepared accessor.

Conceptually:

```rust
struct ExecutableDataComponentAccess {
    component: DataComponentId,
    logical_index: u32,
    cache: Cell<Option<PreparedDataComponent>>,
}

struct PreparedDataComponent {
    descriptor: RuntimeDataDescriptorId,
    product_slot: u32,
    representation: PreparedSlotRepresentation,
}
```

The portable authority remains `DataComponentId` / existing stable Data semantic identity.

VM-local descriptor IDs are reconstructed and never serialized.

## Exact-site hot path

For a closed/exact materialized Data receiver:

```text
receiver
 -> Data descriptor id
 -> expected descriptor == prepared descriptor?
      yes -> prepared product slot -> ProductStorage load / Rep.read
      no  -> generic descriptor/component resolver
             -> refresh only when semantically legal
```

For generic/template Data, descriptor identity may vary per invocation. Do not incorrectly pin one specialization.

Use either:

- no cache for template sites; or
- a one-entry descriptor→prepared-slot cache if measurement justifies it.

Do not add an unbounded specialization map per call site.

## LANG005 virtual products

The existing product optimizer is already complete and production-enabled.

For a virtualized product:

```text
component projection -> virtual scalar Value frame slot
```

No `GetDataComponent`, descriptor lookup or `ProductStorage` access should execute.

opt.runtime.ecom-attribution must count `ProductOptimizationDecision` / `MaterializationReason` so opt.data.component-field-access-specialization is not blamed for work the compiler should have removed.

## Trait-selected DataComponent

`ExecutableTraitSelectionTarget::DataComponent` already expresses that a requirement is fulfilled by a Data component rather than a callable.

Route it through the same prepared/generic Data projection substrate.

Do not synthesize a Method/closure merely to reuse call activation.

## Represented physical slots

A represented component can require `StorageRepresentation` / `Rep.read`.

Knowing the logical component statically does not authorize synchronous raw storage access.

The prepared accessor records enough information to enter the existing represented-slot continuation exactly as the current generic path does.

## Semantic categories that remain separate

Do not mix into this ticket:

- ordinary mutable class fields;
- user getters;
- ADT payloads unless they already share ProductStorage helpers;
- hidden attribute storage;
- foreign receiver layout guards.

A user getter remains a call even if its surface name resembles a Data component.

## Source-free artifacts

If Slice B adds executable metadata:

- persist stable Data component identity, or reconstruct it from existing portable trait/data projection;
- materialize VM-local descriptor/cache state fresh;
- validate component belongs to the declared Data owner;
- reject invalid component indexes/owner mismatch;
- no source fallback.

Slice A requires no artifact change.

## Counters

For each benchmark report:

- `GetDataComponent`;
- `GetDataProductSlot`;
- Data classification count;
- descriptor lookup count;
- ProductLayout lookup count;
- component-slot mapping count;
- represented reads;
- ProductStorage loads;
- virtual scalar projections.

## Structural acceptance

### Slice A

One ordinary materialized component read performs:

```text
Data classification           <= 1
descriptor lookup             <= 1
component mapping             <= 1
ProductStorage load            1, unless represented
```

No fallback helper repeats those steps.

### Slice B

For prepared exact descriptor hit:

```text
registry component lookup      -> 0
declaration->slot mapping      -> 0
representation discovery       -> 0
descriptor guard               -> 1
storage/Rep read               -> 1
```

## Correctness tests

- fixed non-generic Data;
- generic Data with multiple exact descriptors;
- nested Data;
- represented physical component;
- trait-selected DataComponent;
- wrong receiver;
- malformed artifact component identity;
- forced GC;
- reflection/type test/equality unaffected;
- product optimizer Enabled versus Disabled differential tests.

## Performance gates

- materialized one-field Data read microbenchmark;
- represented Data read control;
- fiscal Rate component workload;
- pricing Money/Policy workload.

## Stop conditions

- If Slice A removes the repeated work and remaining Data projection is below noise, do not build Slice B.
- Do not add another direct Data bytecode.
- Do not consume Value metadata for component access; that is a separate representation concern.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Logical component projection and represented-slot access are present. Slice A focused evidence is recorded in the ticket; Slice B requires workload evidence before further specialization.

Source anchors: `telos-core/src/compiler/lib/product_opt.rs::emit_virtual_projection`; `telos-core/src/vm/data.rs::read_data_component_or_represented`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/data/evaluation/README.md) · [Ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
