---
ticket_code: T0129
---

# opt.runtime.allocation-and-memory-observability — Add structural/allocation observability for semantic optimization closure

Priority: **P0-0**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parent: [opt.runtime.observability-and-performance-qualification](../open/opt.runtime.observability-and-performance-qualification.md)  
Sibling coordination: [opt.semantic.work-attribution-and-budget-diagnostics](opt.semantic.work-attribution-and-budget-diagnostics.md)  
Primary sources: `telos-observability/src/metric.rs`, `telos-semantic/src/checker/inference.rs`, `telos-semantic/src/types/relation.rs`, `telos-semantic/src/types/row_solver.rs`, `telos-semantic/src/session.rs`, `telos-core/src/incremental/engine.rs`

## Ownership boundary

opt.runtime.allocation-and-memory-observability owns **algorithmic structural counters and allocation/memory evidence**.

opt.semantic.work-attribution-and-budget-diagnostics owns **QueryBudget charge attribution** by work kind, callable/source range, loop/probe scope, and exhaustion diagnostics.

Use one observability substrate. If a counter represents both needs, define it once and consume it from both plans.

## Verified existing metrics

Current `PerfCounter` already includes query lifecycle, TypeStore fork/mutation, semantic update/undo, scheduler snapshot entries, relation steps, and generic inference generated/visited/solve counters.

Notable current anchors:

- `GenericInferenceConstraintsGenerated`
- `GenericInferenceSolveCalls`
- `GenericInferenceConstraintsVisited`
- `TypeRelationSubtypeChecks`
- `TypeRelationAssignabilityChecks`
- `TypeRelationSteps`
- `SemanticDbSchedulerSnapshotEntries`
- semantic per-key undo counters
- TypeStore persistent-root/fork counters

Extend rather than replace.

## Required structural counters

### Inference

- evaluated constraints;
- requeues;
- duplicate enqueue prevented;
- queue peak;
- variable mutations;
- representative hops;
- metadata linear scans;
- whole provenance entries rebuilt/moved;
- local provenance bucket merge entries.

opt.semantic.work-attribution-and-budget-diagnostics separately attributes the corresponding charged work units.

### Relations

- memo hit/miss/in-progress;
- definitive inserts;
- non-cacheable terminal outcomes;
- memo peak;
- recursive TypeData clones;
- lane/obligation temporary elements.

### Rows

- whole solver clones;
- checkpoint/commit/rollback;
- undo entries;
- rolled-back fresh vars;
- normalization hit/miss;
- fields copied;
- lacks entries examined;
- row shape temporary elements/output equations.

### Rewriting / TypeStore

- substitution relevance skips/memo hits/nodes visited/parents rebuilt;
- child elements copied;
- interner hit/miss by coarse variant;
- structural hit-path key-copy proxy;
- historical parameter scan entries.

### DB / snapshot / lowering

- scheduler/dirty transaction snapshot and membership-undo entries;
- actual named snapshot materialization events + element counts;
- roots retained/replaced;
- module lowering recompute/reuse;
- executable analyses visited;
- executable modules rebuilt/reused.

## Metric design

- monotonic counters for work;
- gauges/distributions for live/peak/cardinality;
- no per-QueryKey metric names;
- detailed identity in optional trace records;
- transitional “should reach zero” counters are acceptable;
- counters disabled with the feature must compile away or remain low-overhead according to existing observability conventions.

## Allocation evidence

Use a feature-gated counting allocator or profiler plus structural element counters.

Desired phase scopes:

- checker/inference/relation;
- row/substitution;
- snapshot publication;
- lowering.

Do not use allocator-instrumented timings as normal release timing if the allocator materially perturbs execution.

## Harness

Deterministic scenarios from the verification matrix should emit machine-readable counters:

- inference sparse island;
- repeated relation DAG;
- failed row transaction;
- irrelevant substitution tree;
- large DB tiny transaction;
- 10k snapshot local edit;
- multi-module lowering local edit.

## Verification tests

Add focused tests for the instrumentation itself:

1. feature-disabled build still compiles and executes without requiring perf context;
2. one synthetic inference constraint increments generated/evaluated counters exactly as intended;
3. memo-hit fixture distinguishes relation requests from unique computations;
4. failed row transaction records one rollback and the exact undo-entry class used;
5. semantic DB transaction fixture records scheduler/dirty snapshot or delta entries consistently with the implementation stage;
6. snapshot fixture increments named materialization counters at actual materialization sites rather than a hard-coded aggregate;
7. lowering fixture distinguishes recomputed from reused modules;
8. counter reset/snapshot semantics do not leak values between independent perf contexts/tests.

Do not assert wall-clock timing in unit tests.

## Overhead qualification

Measure:

- normal release instrumentation disabled;
- perf-observability enabled with aggregate counters;
- detailed tracing if present.

Aggregate counter mode should not itself dominate the microbenchmarks it is intended to observe.

## Closure

Every P0/P1 SCO ticket has a direct structural counter/proxy, no duplicate SBUD telemetry exists, instrumentation tests prove counter semantics, and observability overhead is measured/bounded.

## Next-wave execution linkage (2026-12-05)

Residual implementation/qualification: [opt.compile.qualification-baseline](../open/opt.compile.qualification-baseline.md). Preserve existing verified foundations and original authority/resource contracts. This linkage is planning only, not new production implementation or performance evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
