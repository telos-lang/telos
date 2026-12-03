# SCO-014 — Add allocation/work observability required to qualify semantic optimizations

Priority: **P0**  
State: **OPEN / measurement gap confirmed**  
Parent: OPT-010  
Primary sources: `telos-observability/*`, semantic DB/checker/type-store counters, compiler phase instrumentation  
Blocks/feeds: every other SCO ticket.

## Problem

Telos already has strong performance counters for query lifecycle, relation steps, inference sessions, provider wall time, invalidation and several build phases. The remaining optimization program, however, specifically targets allocation pressure and work amplification that current counters do not fully expose.

Without these metrics, a patch can reduce wall time on one fixture while increasing retained memory or merely shifting work between phases.

## Required instrumentation

Use the existing observability framework. Do not create a parallel telemetry subsystem.

### Inference

Add counters/gauges for:
- constraints generated;
- constraints evaluated;
- constraints requeued;
- duplicate enqueue prevented;
- max worklist length;
- inference variables created;
- variable semantic mutations;
- lower/upper bound insertions;
- full constraint-vector clones (temporary migration counter; target zero);
- full var-term/bound clones if measurable.

### Relation

- requests;
- unique computations;
- memo hit/miss/in-progress hit;
- memo peak entries;
- full `TypeData` recursive clones (migration counter);
- temporary obligation/lane allocations or element counts;
- relation steps.

### Row solver

- checkpoints/commits/rollbacks;
- undo entries;
- whole solver clones (target zero);
- normalization requests/hits/misses;
- fields copied during normalization;
- lacks lookups/scans.

### Substitution/interner

- substitution requests/memo hits/relevance fast-path;
- structural nodes rebuilt;
- child elements allocated/copied;
- TypeStore intern requests/hits/misses by coarse variant;
- interner hit-path owned key clones;
- historical parameter full scans.

### Publication/lowering

- snapshot full-map materializations by named root;
- snapshot roots retained/replaced;
- module/callable lowering recomputed/reused;
- executable modules rebuilt/reused;
- analyses visited during runtime-root extraction.

## Allocation bytes

Add a test/perf feature with a counting allocator or allocator hooks capable of phase-scoped:
- allocation count;
- allocated bytes;
- deallocated bytes if available;
- peak outstanding bytes if practical.

This must be off by default and low-enough overhead for controlled benchmarks. Do not depend on allocator instrumentation for normal release execution.

If a counting global allocator would interfere with existing tooling, use an external profiler plus structural element counters. Exact byte attribution is preferable but not mandatory for every unit test.

## Phase ownership

Counters should be attributable to at least:
- parse/link;
- semantic structure;
- checker/inference/relation;
- snapshot freeze/publication;
- lowering;
- artifact encode/validation.

Avoid double-counting nested phase spans in aggregate reports.

## Benchmark harness

Add or extend a dedicated semantic optimization perf harness with deterministic synthetic workloads:
- constraint chain/diamond;
- repeated subtype DAG;
- large union/intersection;
- row normalization/rollback;
- substitution tree;
- 10k declaration local edit;
- multi-module lowering local edit.

The harness should print machine-readable counters plus a concise human summary.

## Regression assertions

Unit tests may assert exact zero/nonzero structural counters when deterministic:
- no full inference scan/clone after SCO-001;
- no full row solver clone after SCO-005;
- no full snapshot map materialization after SCO-010;
- unrelated module lowering recompute zero after SCO-011.

Do not assert noisy wall time in unit tests.

## Release evidence

For performance claims, follow OPT-010:
- exact revision/toolchain/Universe/input fingerprints;
- successful complete runs only;
- matched cold/warm state;
- multiple trials;
- wall/user/sys/RSS and relevant structural counters.

## Acceptance

- every P0/P1 SCO optimization has a directly relevant structural counter;
- allocation-heavy tickets can demonstrate before/after element/byte reductions;
- instrumentation overhead is measured and acceptable in its enabled mode;
- normal production builds do not retain unbounded per-event telemetry;
- no second observability framework is introduced.

## Non-goals

- competitive public benchmarking;
- making telemetry always-on at high detail;
- replacing profilers with counters.
