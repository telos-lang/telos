---
ticket_code: T0067
---

# opt.runtime.ecom-attribution — Attribute Ecom guest-runtime cost with zero-cost-off counters

Priority: **P0 / first implementation**  
State: **OPEN**
Primary workloads: all Ecom runtime benchmarks.  
Canonical owners: opt.runtime.observability-and-performance-qualification, PERF003.C1 performance instrumentation, existing `opcode-histogram`.

2026-12-06 reconciliation: [rank 0](../../logs/planning/optimization/program/evidence/post-weave/rank-00-opt.compile.qualification-baseline-opt.runtime.ecom-attribution.md) provides release baselines and broad runtime counters, but its three Ecom records report `bound=0` and the other callable representation counts are also zero. The acceptance question identifying Ecom's `apply` representation therefore remains unanswered; keep opt.runtime.ecom-attribution open.

## Problem

The current Ecom measurements prove that release execution is substantially faster than the uncontrolled debug run and that pricing scales approximately linearly, but they do not identify which runtime mechanisms consume the measured guest-execution time.

No optimization ticket after this one should be accepted on source intuition alone.

The repository already has the correct instrumentation philosophy:

- `telos-core/src/opcode_stats.rs`;
- feature `opcode-histogram`, compiled out by default;
- deterministic opcode/pair counting;
- the established rule that **counting builds are never timed**;
- `telos-observability` and PERF003.C1 for coarse phase/metric reporting.

opt.runtime.ecom-attribution must extend those systems. It must not introduce a second general telemetry framework.

## Recommended solution — normative

Use **two complementary instrumentation layers**.

### 1. Extend the existing feature-gated hot-path counter substrate

Add a feature such as `runtime-counters` or extend the existing performance-instrumentation feature family.

Requirements:

- all increments compile out when the feature is disabled;
- counters are plain thread-confined integers, not atomics, for VM-local execution;
- do not add dynamic recorder dispatch to `run_until_inner`, `invoke_at`, numeric operator bytecodes, or allocation paths;
- continue using `opcode-histogram` for opcode and static-successor pair counts instead of duplicating them.

A conceptual VM-local record is:

```rust
#[cfg(feature = "runtime-counters")]
struct RuntimeCounters {
    sends: SendCounters,
    bilateral: BilateralCounters,
    callables: CallableCounters,
    products: ProductCounters,
    frames: FrameCounters,
    safepoints: SafepointCounters,
}
```

Heap/GC allocation counters may live on `Heap` under the same feature and be merged into the final report.

### 2. Use `telos-observability` only for coarse reporting

Use the existing observability/reporting layer to emit or aggregate the final run-level record.

Do not call a general metric recorder once per opcode/send.

The hot counter substrate answers "how many?" and observability answers "which run/build/workload did these counts belong to?"

## Exact counter set

### Existing opcode evidence

Reuse:

- opcode executions;
- static successor pairs;
- closure/IP coordinates already supported by `opcode-histogram`.

### Ordinary send

Count:

- `Invoke`/fused invocation executions;
- ordinary IC hit;
- ordinary IC miss;
- `Value::class` performed before IC;
- selector decode;
- invocation-layout construction;
- rest lookup;
- dNU;
- dispatch-world capture;
- call-environment recipe present;
- type-environment materialization;
- conformance-environment materialization;
- selected method activation.

### Bilateral operators

Count executions of:

- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`;
- `DisarmBilateralCandidate`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- `ValidateOrdering`.

Also count successful candidate orientation:

- direct;
- reflected;
- fallback after Unsupported;
- exhausted.

Compile/lowering evidence should separately count semantic bilateral-plan shapes:

- direct only;
- reflected only;
- both candidates;
- no executable candidate.

### Callable capabilities

Keep these separate:

- exact live `Family` activation;
- pattern `Family` activation;
- `BoundMethod` activation;
- `MethodFamily` / `BoundMethodFamily`;
- unbound-family conversion/bind;
- exact Family selector decode;
- exact Family method lookup;
- future exact Family cache hit/miss.

Do not aggregate live Family and BoundMethod: they have different dispatch semantics.

### Data/products

Count:

- `ConstructData`;
- `LoadDataSingleton`;
- `GetDataComponent`;
- `GetDataProductSlot`;
- data-construction descriptor cache hit/miss;
- descriptor registry lookup;
- represented-slot path;
- `ProductStorage` component load;
- `DataObject` heap allocation.

Add **compiler-side product-plan counts** using the existing LANG005 optimizer:

- `Virtualize`;
- `Materialize(MaterializationReason::<variant>)`;
- ephemeral projection;
- rematerialization.

These are compile-time structural metrics and must not be emitted inside the benchmark timer.

### Frames/interpreter

Count:

- dispatch iterations;
- source frame pushes;
- source returns;
- native activations;
- native reentry;
- exception unwind;
- non-local return;
- fiber switch.

### Safepoints/execution control/reactor

Count:

- `check_execution_control` entries;
- active execution-control entries;
- deadline checks;
- allocation full-heap refreshes;
- `service_gc_safepoint`;
- GC due / collection taken;
- reactor `try_recv` probes;
- zero-timeout OS polls;
- worker completions drained.

### Heap/GC

By coarse object category:

- allocations;
- estimated logical bytes;
- collections;
- roots;
- marked/live objects;
- swept objects;
- collection phase duration where timing is coarse enough not to perturb per-object work.

For Data, descriptor ID may be counted under the feature so Money/Rate/Policy can be distinguished without storing source spans per object.

## Measurement protocol

For each benchmark:

1. build a default release executable and preserve it;
2. build a counter-enabled release executable separately;
3. obtain deterministic structural counts from the counter build;
4. rebuild/restore the default release executable if the feature build overwrites it;
5. obtain wall-clock timing only from the default build;
6. use the same source/artifact/toolchain for both.

This follows the existing perf-log rule.

Do not publish timing from `opcode-histogram` or `runtime-counters` builds.

## Ecom report

For each Ecom registration record at least:

```text
commit / executable hash
artifact hash
profile + feature set
warmup count
measured samples

elapsed median/min/max
iterations

bytecodes / iteration
ordinary sends / iteration
IC hits / misses
bilateral candidate operations / iteration
source/native activations / iteration
exact Family activations / iteration
Data constructions / iteration
Data heap allocations / iteration
component loads / iteration
reactor polls / bytecode
GC cycles + GC time
```

Normalize pricing by order and fiscal by rate application.

## Implementation slices

### opt.runtime.ecom-attribution (slice A) — extend opcode/run report

Add no new mechanism besides existing opcode histogram integration and run metadata.

### opt.runtime.ecom-attribution (slice B) — call/operator counters

Instrument `invoke_at`, bilateral bytecodes and activation seams.

### opt.runtime.ecom-attribution (slice C) — product/allocation counters

Expose LANG005 `MaterializationReason` counts and Heap object-category counts.

### opt.runtime.ecom-attribution (slice D) — safepoint/reactor/GC counters

Instrument execution-control, reactor ingress and collection boundaries.

Do not land all counters as unconditional production fields.

## Acceptance

opt.runtime.ecom-attribution is complete when the three Ecom benchmarks can answer, with counts:

1. how many warm ordinary sends still decode selector/layout structure;
2. how much bilateral machinery executes per fiscal application;
3. which callable representation executes Ecom's bound `apply`;
4. why hot Data constructions are or are not virtualized by LANG005;
5. how many materialized Data objects remain;
6. how many reactor/channel/OS probes occur per bytecode;
7. how much collection is actually performed.

## Stop conditions

- If a proposed counter requires allocation or dynamic dispatch in a per-opcode/per-send path, redesign it.
- If the feature-disabled binary contains the counter machinery, the implementation fails the zero-cost-off requirement.
- If a count cannot change an optimization decision, do not add it merely for completeness.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Intrinsic attempt/hit/miss, allocation and fusion counters exist. The ticket records matched baseline evidence. Callable representation and bilateral attribution still need an end-to-end Ecom report.

Source anchors: `telos-core/src/vm/runtime_counters.rs::RuntimeIntrinsicCounters`; `telos-core/src/vm/send.rs::activate_bound_method`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
