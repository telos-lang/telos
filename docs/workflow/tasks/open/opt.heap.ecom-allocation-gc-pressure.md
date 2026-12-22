---
ticket_code: T0077
---

# opt.heap.ecom-allocation-gc-pressure — Attribute residual allocation pressure and remove the cheapest proven sources first

Priority: **P1–P2 / evidence-driven**  
State: **OPEN**
Primary workload: pricing; fiscal is the control.  
Depends on: opt.runtime.ecom-attribution; coordinate completed LANG005 optimizer and opt.heap.guest-allocation-and-collection/MEMM001.

Implemented slices: [rank 17](../../logs/planning/optimization/program/evidence/post-weave/rank-17-opt.heap.ecom-allocation-gc-pressure-construct-data.md) records the small-arity stack-buffer path; [rank 19](../../logs/planning/optimization/program/evidence/post-weave/rank-19-RIF-phaseG-ProductStorage.md) records inline `ProductStorage` words and Ecom measurements.

## Problem

Pricing may still create many short-lived materialized Data values, but two allocation domains must be separated:

### Guest heap

- `DataObject`;
- Family/callable objects;
- closures;
- LargeInt;
- strings/collections.

### Rust host temporaries

Current Data construction includes concrete host allocation candidates such as:

```rust
self.stack.drain(...).collect::<Vec<Value>>()
```

followed by argument→component remapping that can allocate another component `Vec`.

Selector/layout reconstruction and other runtime helpers can also allocate host temporaries.

Guest-heap counters do not see these costs.

## Current accounting caveat

`Heap::live_estimated_bytes` is updated at object insertion and periodically recomputed.

Current `estimated_object_bytes` only adds owned-capacity estimates for selected object variants; `Object::Data` falls through the generic case, so ProductStorage backing is not fully represented by that logical byte estimate.

Mutable capacity changes can also make insertion-time estimates stale; opt.heap.guest-allocation-and-collection owns continuous mutation-aware accounting.

Therefore do not interpret current `live_estimated_bytes` as exact RSS or complete Data bytes.

## Recommended solution — phase 1: attribution only

### Guest allocation counters

Under opt.runtime.ecom-attribution's feature-gated counters, classify `Heap::insert` by object category.

For Data additionally count descriptor ID.

At collection record by category:

- live/surviving;
- reclaimed.

No per-object lifetime timestamp is required.

### Data logical-byte estimator

Before using byte-normalized Data evidence, extend the logical estimator to include `DataObject/ProductStorage` backing according to its actual storage representation.

Keep the estimate explicitly labeled **logical estimated bytes**, not allocator RSS.

Broad mutable-capacity accounting remains opt.heap.guest-allocation-and-collection.

### Host allocation evidence

Use an allocator/profile tool or coarse feature-gated counters at known construction sites.

Do not instrument every Rust allocation manually.

At minimum inspect:

- `ConstructData` argument `Vec`;
- argument-to-component remap `Vec`;
- selector/layout temporary allocations before opt.call.predecoded-call-sites;
- route/candidate temporary vectors;
- BigInt allocations.

## Required Ecom report

For pricing:

```text
Money source constructions/order
Money virtualized/order
Money materialized/order
Money DataObject allocations/order
Money logical bytes/order
Money survivor ratio

host temporary allocations in Data construction/order

collections
objects marked/swept
GC wall share / pause distribution
Heap::alloc / ProductStorage / ConstructData profile share
```

Fiscal provides the non-Data-allocation control.

## Recommended solution — phase 2: remove host Data-construction temporaries if they are hot

If small-arity Data construction host allocation is material, reuse the project's existing "inline common arity, heap fallback for large arity" principle.

Implement a small fixed argument buffer, conceptually:

```rust
enum DataArguments {
    Inline { len: u8, values: [Value; 8] },
    Heap(Vec<Value>),
}
```

or reuse an existing primitive-ABI small-argument container if it is suitable.

For arity <= 8:

1. copy the argument stack window into the fixed buffer;
2. truncate the stack;
3. map arguments into another fixed component buffer when component count <= 8;
4. pass a slice to `ProductStorage::from_values` / representation builder;
5. allocate no Rust `Vec`.

Large arity falls back to current Vec logic.

Do not optimize Money by name; the path is generic Data construction.

If represented Data construction requires continuation-owned values, copy the small buffer into the continuation's required owned form only where the continuation actually needs ownership.

## Recommended solution — phase 3: use upstream structural optimizations before collector redesign

Order:

1. completed LANG005 virtualization attribution;
2. opt.call.predecoded-call-sites host selector/layout cleanup;
3. opt.data.compact-immutable-values residual compact Data only if justified;
4. small-arity construction temporary removal;
5. opt.heap.guest-allocation-and-collection proportional byte accounting/pressure;
6. only then reconsider collector architecture.

Do not jump directly to a nursery/generational collector.

## When a nursery becomes justified

Open a separate collector design only if, after the work above:

- guest allocation rate remains high;
- most allocated objects die young;
- mark/sweep time is a top residual runtime cost;
- repeated tracing of the live old set is visible;
- expected write-barrier cost is acceptable.

opt.heap.ecom-allocation-gc-pressure itself does not implement the nursery.

## GC phase timing

If GC is material, split coarse collection timing into:

- root enumeration;
- mark;
- sweep;
- post-accounting/side-table pruning.

One timestamp per phase is acceptable.

Never time per object.

## Trigger attribution

Record collection trigger:

- ordinary object-count threshold;
- stress mode;
- allocation/resource limit;
- explicit `System.gc`/test.

Do not attribute teardown/explicit collection to steady-state pricing.

## Correctness

Allocation optimizations must preserve:

- stack/root safety while values are copied out of the operand window;
- reentry constraints;
- represented Data continuation ownership;
- generic descriptor mapping;
- source argument evaluation order;
- GC stress;
- allocation-budget semantics.

## Structural acceptance

If small-arity host-buffer work lands:

```text
Rust Vec allocations for arity<=8 ConstructData -> 0
guest DataObject count                          -> unchanged by this slice
semantic construction result                   -> unchanged
```

If opt.data.compact-immutable-values lands:

```text
eligible residual DataObject allocations -> 0
```

## Stop conditions

- If GC is <noise after upstream allocation removal, close the collector part.
- Do not call logical estimated bytes RSS.
- Do not rewrite the collector inside this ticket.
- Do not add per-allocation source spans or heavy profiler metadata to production hot paths.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Small-arity construction and inline storage are recorded as landed. Separate allocation counts, collector time and physical memory before proposing collector changes.

Source anchors: `telos-core/src/vm/data.rs::construct_data_value_from_slice`; `telos-core/src/product/storage.rs::ProductStorage`; `telos-core/src/vm/gc.rs::service_gc_safepoint`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
