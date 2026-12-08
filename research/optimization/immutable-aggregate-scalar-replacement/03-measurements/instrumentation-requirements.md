# M3 instrumentation requirements

Evidence date: 2026-12-08. This document specifies observation requirements only; no production instrumentation was added.

## Existing usable infrastructure

Two independent observability systems already exist and should be reused.

### Compiler perf observability

telos-observability exposes aggregate PerfCounter values and attributed spans. Compiler lowering already increments:
- CompilerProductVirtualized
- CompilerProductMaterialized

The current increments occur while lowering eligible local binding decisions. They are aggregate only: they do not retain MaterializationReason, source range, leaf count, use summary or ephemeral projection identity. They also do not constitute dynamic execution counts.

### VM runtime counters

The runtime-counters feature provides VM-local, zero-cost-off counters plus HeapCounters. Existing useful observations include:
- GetDataComponent/GetDataProductSlot and descriptor/map/storage/represented-path work;
- scratch reserve/release operations;
- send, callable and frame activation counts;
- dispatch iterations;
- heap total allocations and estimated bytes;
- Data allocations and Data allocations by runtime descriptor;
- GC collection/mark/sweep/time counters.

The benchmark runner resets runtime and heap counters after warmup and dumps them for the measured window.

ProductCounters declares construct_data, load_singleton and data_object_alloc fields, but live source contains no increment sites for those three fields. Do not interpret their current zero values as absence of the operation. HeapCounters.data_allocations is the existing authoritative dynamic Data allocation count.

## Minimum missing instrumentation

M3 needs only the following additions before architectural profiling:

1. Planner record: one structured record per ProductFunctionPlan candidate and ephemeral projection, including owner, source range, BindingId when present, product kind, leaf count, decision, MaterializationReason and ProductUseSummary.
2. Materialization-site record: every call to the common virtual rematerialization path must carry a structured cause and emitted instruction location.
3. ConstructData execution: activate the existing ProductCounters.construct_data field at the bytecode dispatch boundary. Likewise activate load_singleton only if singleton execution is relevant to the report.
4. DataObject allocation: prefer HeapCounters.data_allocations/data_descriptor_counts as the allocation authority. Either remove/derive ProductCounters.data_object_alloc or increment it at the one actual DataObject allocation authority; never maintain two disagreeing counts.
5. ProductStorage attribution: distinguish logical DataObject allocation from payload-storage work, including inline small-word storage versus external payload if applicable.
6. Source-site correlation: for diagnostic/profile builds only, correlate executable prototype + ip to compiler materialization/source site without expanding the stable artifact schema in the first slice.

## Required cause vocabulary

Reuse MaterializationReason for planner rejection. Runtime/codegen materialization needs a separate enum because rejection and rematerialization are different events. Initial causes should cover:
- explicit whole-value read;
- callable receiver;
- callable argument;
- return boundary;
- capture;
- nested subshape;
- structural observation;
- join reconciliation;
- loop boundary;
- canonical fallback.

Add a cause only where the compiler can identify it at the common materialization call. Do not infer cause from bytecode after the fact.

## Measurement invariants

Static candidate count != emitted materialization sites != dynamic ConstructData executions != DataObject allocations.

A single hot ConstructData site can dominate a workload. Nullary Data uses immediate singleton representation and must not be counted as failed scalarization. Represented components may execute initialization without changing semantic Data identity; report represented-path counts separately. Runtime-counters builds are for operation attribution, not wall-clock speed claims.

## Compiler-cost instrumentation

IASR analysis must also record:
- planner duration;
- candidate/leaf counts;
- worklist/edge visits for future propagation;
- bailout/budget counts;
- peak or sampled compiler memory where the existing performance harness supports it.

Keep these facts demand-driven in compiler/lowering work. Do not make them eager semantic query products merely to collect telemetry.

## Data allocation accounting correction

Do not label HeapCounters.total_allocations or data_allocations as host allocator calls. They count guest Object arena insertions.

For product-specific allocation pressure, add targeted zero-cost-off counters at the owning allocation sites rather than a production global allocator hook:
- DataObject box constructions;
- ProductWords::Heap allocations and requested word bytes;
- optionally inline ProductStorage constructions, to compare construction work without allocation.

Record size_of::<DataObject>() and ProductStorage/word lengths in the benchmark provenance. If allocator-exact requested bytes are required for a research discriminator, use a dedicated counting-allocator test/process like existing artifact allocation tests, not the ordinary runtime timing binary.

Also correct or supplement estimated_object_bytes for Data before using HeapCounters.total_estimated_bytes as an IASR byte metric. Until then, label it explicitly as incomplete for Data secondary storage.

## Represented-adapter attribution

Add explicit runtime-counters fields for represented Data when measuring IASR:

- represented_data.initialize_attempts;
- represented_data.initialize_completions;
- represented_data.read_attempts;
- represented_data.read_completions;
- represented_data.initialize_failures/transfers where cheaply observable;
- represented_data.read_failures/transfers where cheaply observable.

The purpose is semantic as well as performance attribution: an IASR A/B run must demonstrate whether adapter executions changed. For current semantics, a reduction in effectful initialize/read count is not automatically a successful optimization.

Do not merge these with represented_slot_path. That existing counter records that the representation path was selected, not which adapter calls completed or whether construction allocated.
