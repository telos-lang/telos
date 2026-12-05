# RTO-001 — Attribute Ecom guest runtime before changing execution architecture

Priority: **P0 / first**  
State: **OPEN**  
Existing owner: [OPT-010](../../optimization/tickets/OPT-010-observability-and-performance-qualification.md)  
Primary workloads: all three Ecom `@bench` registrations.

## Problem

The preliminary Ecom release results are strong enough to rank broad runtime hypotheses, but not strong enough to assign cost to VM mechanisms. The current benchmark timer correctly excludes semantic/build preparation, yet it reports only aggregate guest duration. We do not know how many bytecodes, sends, operator probes, frame activations, object allocations, GC cycles, selector decodes, layout constructions, type-environment materializations, or reactor polls occur per iteration.

Without that attribution, later tickets risk optimizing mechanisms that are already cheap or absent from these exact workloads.

## Required source work

Extend the existing observability/performance infrastructure rather than adding a second metrics system.

Primary seams:

- `telos-observability/src/metric.rs` and existing runtime recorder APIs;
- `telos-core/src/vm/dispatch.rs::run_until_inner`;
- `telos-core/src/vm/dispatch.rs::invoke_at`;
- `telos-core/src/vm/send.rs` method/Family activation;
- `telos-core/src/vm/gc.rs`;
- `telos-core/src/heap/mod.rs`;
- numeric bilateral/primitive dispatch paths;
- Archon/testkit benchmark reporting only for extracting the already-collected counters outside the timer.

Instrumentation must be feature-gated or recorder-gated. Do not put string formatting, allocation, timestamp reads, or unbounded maps into the normal hot path.

## Minimum counter set

### Interpreter

- total executed bytecodes;
- count by opcode;
- adjacent opcode-pair counts for fusion candidates;
- dispatch-loop iterations;
- frame changes observed by the callable-hoist guard.

### Calls

- ordinary `Invoke` count;
- inline-cache hit, miss, invalidation and route-head fallback;
- `Value::class` calls attributable to send guards;
- `decode_selector` calls attributable to guest execution;
- `invocation_layout_for_selector` calls;
- `InvocationLayout` constructions/clones and label elements copied;
- dispatch-world capture/clone counts;
- exact selected call activations;
- checked-return-boundary preparation;
- runtime type environment and conformance environment materialization.

### Families/callable capabilities

- exact bound Family/function activations;
- pattern/wildcard Family activations;
- candidate enumeration counts;
- selector encode/decode in Family activation;
- acquired-callable world captures/leases.

### Operators

- bilateral operator candidate probes;
- exact-left vs reflected-right selection;
- native immediate integer primitive entries;
- BigInt promotion/fallback;
- Unsupported/decline fallbacks.

### Fields/data

- `GetField` / component reads;
- data/ADT registry lookups from value classification;
- representation guard checks.

### Memory

- allocation count by `Object` variant or stable category;
- logical bytes allocated by category;
- peak live guest objects/bytes;
- GC cycle count;
- roots/edges traced;
- objects/bytes swept;
- GC wall duration distribution;
- object kinds surviving/reclaimed where cheap enough to collect.

### Safepoints/control

- `check_execution_control` calls and slow entries;
- `service_gc_safepoint` calls;
- reactor ingress channel probes;
- OS readiness polls;
- GC pending branches taken.

## Benchmark protocol

Produce a **same-source** release baseline. Hold fixed:

- host commit;
- Ecom artifact bytes;
- dependency artifacts;
- Universe artifact;
- benchmark registration/Test ID;
- release features;
- CPU governor/power state as far as practical.

Do not run Cargo compilation concurrently.

Use at least three warmups and five measured iterations. Report median and range; the existing averages may be retained only as provisional historical evidence.

Also produce a normal release build without instrumentation to measure observer overhead.

## Derived per-unit report

For each registration report counters both total and normalized:

```text
bytecodes / order
ordinary sends / order
IC hit rate
selector decodes / order
layout builds / order
operator probes / order
frame pushes / order
Money/Data allocations / order
allocated bytes / order
GC ns / order
safepoint polls / bytecode
```

For fiscal normalize per `Rate.apply`.

## Decision gates

RTO-001 is not complete until it can answer:

1. What percentage/order of runtime is plausibly dispatch preparation versus interpreter loop versus arithmetic versus allocation/GC?
2. Does pricing actually allocate approximately three `Money` objects per iteration?
3. Are ordinary call sites predominantly monomorphic and cache-hit?
4. How many selector/layout reconstructions occur on cache-hit calls?
5. How many bilateral operator probes occur inside one fiscal application?
6. Is GC time significant enough to prioritize RTO-011?
7. Are per-opcode reactor/control checks visible enough to prioritize RTO-008 before representation work?

## Acceptance

- Counters are deterministic for a deterministic benchmark modulo GC timing.
- Instrumented and uninstrumented runs return identical benchmark results.
- Observer overhead is measured.
- No benchmark timer includes compilation or metric rendering.
- A report updates the RTO ticket ranking with confirmed/falsified hypotheses.


## Detailed instrumentation architecture

### Keep counters close to the mechanism

Prefer counters at the semantic action boundary rather than inferring behavior from generic function-entry counts.

Examples:

- increment `selector_decode_hot` at the selector decode used by executable invocation, not every diagnostic decode in the process;
- count `invoke_ic_hit` only after class/world guard success;
- count `runtime_type_environment_materialize` only when materialization actually executes, with a separate `recipe_present` count;
- count guest allocation in `Heap::alloc` by stable object category, then optionally supplement with higher-level "Money/Data constructor" counters where descriptor identity is available.

This distinction matters because otherwise a counter may grow for cold diagnostics or artifact setup and incorrectly implicate the guest hot path.

### Counter storage

Use the existing observability recorder pattern. The ideal hot operation is:

```text
feature/recorder enabled?
  -> integer increment
```

Avoid:

- `HashMap<String, _>` lookup per opcode;
- dynamic label construction;
- source-range formatting;
- timestamps on every operation.

For opcode histograms, a fixed array indexed by opcode discriminant is preferable if the current enum/wire representation provides a stable local indexing function. Do not make the portable opcode number part of metrics semantics unnecessarily.

### Duration measurement

Use duration spans only for coarse operations:

- complete benchmark body;
- GC cycle;
- possibly generic resolution slow path;
- possibly environment materialization.

Do not timestamp every send/operator. Counts plus sampling profiler data are better for hot events.

### Object-category attribution

Define stable diagnostic categories such as:

```text
String
List/Array
Instance
Class
Closure
Method
Family
Data
Adt
LargeInt
Existential
Buffer/Bytes
Other
```

If `Object` changes, metrics should fail compilation or map new variants to an explicit `Other` that is audited. Silent omission is worse than coarse attribution.

Where Data descriptor identity is available, add a bounded top-level count for the benchmark-relevant data constructor IDs rather than storing an unbounded per-type map in the VM.

## Suggested implementation slices

### RTO-001.A — opcode and call counters

Files:

- `telos-core/src/vm/dispatch.rs::run_until_inner`;
- `invoke_at`;
- `telos-observability` registry.

Deliver:

- opcode histogram;
- Invoke count;
- IC hit/miss;
- frame push/pop.

This slice alone should already explain a substantial fraction of fiscal.

### RTO-001.B — selector/layout/Family counters

Files:

- `vm/send.rs`;
- selector decode helpers;
- Family acquisition/activation.

Deliver:

- hot selector decodes;
- layout builds/clones;
- Family candidate enumeration;
- exact bound activations.

This is the direct gate for RTO-002/RTO-005.

### RTO-001.C — operator counters

Instrument bilateral dispatch at the semantic candidate-selection seam, not only the native Number primitive.

Deliver:

- generic operator sites;
- left/right candidate choice;
- native immediate hit;
- BigInt promotion;
- decline/Unsupported.

### RTO-001.D — allocation/GC counters

Reuse OPT-013 metrics where possible.

Deliver:

- object categories;
- allocation bytes;
- GC cycles/time;
- survivors/reclaimed.

## Report format

For each benchmark, produce a compact table like:

| Metric | Total | Per order/application |
|---|---:|---:|
| bytecodes | ... | ... |
| ordinary invokes | ... | ... |
| IC hit rate | ... | — |
| selector decodes | ... | ... |
| layouts built | ... | ... |
| bilateral probes | ... | ... |
| frames pushed | ... | ... |
| Data objects | ... | ... |
| GC time | ... | ... |

Then add an interpretation paragraph that explicitly changes the RTO priority if evidence contradicts the original assumptions.

## Failure modes

Instrumentation is considered invalid if:

- enabling it changes selected dispatch behavior;
- counters include warmup/setup while timings exclude them without disclosure;
- GC timing uses per-object timestamps;
- metrics require source files during source-denied execution;
- the observer allocates enough to materially change GC behavior without overhead disclosure.

## Handoff evidence

The implementer should leave:

- exact commands;
- executable/artifact hashes;
- raw counter output;
- uninstrumented timing;
- instrumented timing;
- profile path if profiler used;
- one summarized priority update to `STATUS.md`.


## Counters required by the refreshed source audit

The initial generic counter list should be extended with mechanisms confirmed in current source.

### Bilateral bytecode counters

Count:

- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`;
- `DisarmBilateralCandidate`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- `ValidateOrdering`.

Also count semantic-plan outcomes at compile/lowering if convenient:

- both candidates executable;
- direct-only;
- reflected-only;
- no executable candidate/error.

This makes RTO-003 evidence substantially more precise.

### Family capability counters

Distinguish:

- live exact `Family`;
- pattern `Family`;
- `BoundMethod`;
- `MethodFamily`;
- `BoundMethodFamily`;
- `UnboundFamily`.

For live exact Family, count:

- selector decode;
- shape reconstruction;
- current-world method lookup;
- any future guarded target-cache hit/miss.

Do not aggregate these with BoundMethod; they have different semantics.

### Product/data counters

Distinguish:

- `ConstructData` opcode;
- `LoadDataSingleton`;
- `GetDataComponent`;
- `GetDataProductSlot`;
- descriptor cache hit/miss;
- descriptor lookup;
- represented-slot branch;
- ProductStorage component load;
- virtualized product construction if LANG005 P2 exposes a compiler counter;
- materialized Data allocation.

This is necessary to decide RTO-006/RTO-009.

### Direct selected target counters

Count exact executable target categories:

- trait-selected callable;
- associated target;
- conditional target;
- direct module-function target if implemented;
- data-component target.

This lets RTO-004 choose the category with enough real workload frequency.

## Compile-time versus runtime metrics

Some optimization facts occur during lowering, not execution.

Keep them in a separate compile/lowering report so guest runtime timing remains clean.

Examples:

```text
bilateral plans direct-only/reflected-only/both
product virtualized/materialized plan decisions
call sites with selected exact target
call sites with empty environment recipe
```

These structural compiler counts are valuable when paired with runtime execution counts but must not be emitted inside the benchmark timer.
