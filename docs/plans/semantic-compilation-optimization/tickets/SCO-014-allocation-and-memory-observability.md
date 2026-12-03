# SCO-014 — Add structural/allocation observability for semantic optimization closure

Priority: **P0-0**  
State: **OPEN / existing observability framework verified**  
Parent: [OPT-010](../../optimization/tickets/OPT-010-observability-and-performance-qualification.md)  
Sibling coordination: [SBUD-003](../../semantic-analysis-budget-optimization/tickets/SBUD-003-semantic-work-attribution-and-budget-diagnostics.md)

## Ownership boundary

SCO-014 owns **algorithmic structural counters and allocation/memory evidence**.

SBUD-003 owns **QueryBudget charge attribution** by work kind, callable/source range, loop/probe scope, and exhaustion diagnostics.

Use one observability substrate. If a counter represents both needs, define it once and consume it from both plans.

## Verified existing metrics

Existing PerfCounter already includes query lifecycle, TypeStore fork/mutation, semantic update/undo, scheduler snapshot entries, relation steps, and generic inference generated/visited/solve counters.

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

SBUD-003 separately attributes the corresponding charged work units.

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
- row shape temp elements/output equations.

### Rewriting/TypeStore
- substitution relevance skips/memo hits/nodes visited/parents rebuilt;
- child elements copied;
- interner hit/miss by coarse variant;
- structural hit-path key-copy proxy;
- historical parameter scan entries.

### DB/snapshot/lowering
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
- transitional “should reach zero” counters are acceptable.

## Allocation evidence

Use feature-gated counting allocator or profiler plus structural element counters.

Desired phase scopes:
- checker/inference/relation;
- row/substitution;
- snapshot publication;
- lowering.

Do not use instrumented allocator timings as normal release timing if overhead is significant.

## Harness

Deterministic scenarios from the verification matrix should emit machine-readable counters:
- inference sparse island;
- repeated relation DAG;
- failed row transaction;
- irrelevant substitution tree;
- large DB tiny transaction;
- 10k snapshot local edit;
- multi-module lowering local edit.

## Closure

Every P0/P1 SCO ticket has a direct structural counter/proxy, no duplicate SBUD telemetry exists, and observability overhead is measured/bounded.
