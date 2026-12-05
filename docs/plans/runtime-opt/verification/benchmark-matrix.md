# Runtime optimization benchmark and verification matrix

## Measurement rules

Every timing claim must include:

- branch/commit and relevant dirty-source fingerprint;
- host executable hash;
- Universe/artifact/dependency hashes;
- release profile/features;
- benchmark registration/Test ID;
- warmup count and measured sample count;
- median plus range (and distribution where available);
- system-load note;
- structural counters for the mechanism being changed.

Do not compare debug to release as a speedup result. Do not mix compiler/semantic/artifact timing with guest benchmark time.

## Ecom qualification lane

| Workload | Primary signal | Secondary signal |
|---|---|---|
| `pricingEnterpriseBatch` | call + allocation cost at 10k | short-run GC pressure |
| `pricingStressBatch` | steady-state call + allocation + GC | scaling from 10k |
| `signedFiscalRoundingBatch` | numeric/operator + frame/interpreter cost | essentially allocation-light comparison |

Required correctness output remains unchanged; benchmark bodies must not be rewritten to make the runtime look better.

## Structural counters

RTO-001 should make the following attributable at minimum:

- executed bytecodes by opcode;
- adjacent opcode pairs / candidate fusion pairs;
- ordinary invoke count;
- IC hit/miss/invalidation count;
- selector decodes from hot execution;
- invocation-layout constructions/clones;
- dispatch-world captures;
- generic bilateral/operator resolutions;
- specialized immediate operator hits/fallbacks once RTO-003 exists;
- frame pushes/pops and source/native activation counts;
- bound Family/function activations;
- checked-boundary preparations;
- runtime type/conformance environment materializations;
- field/component reads by representation path;
- heap allocation count and logical bytes by object kind;
- GC cycles, roots, edges traced, objects/bytes reclaimed and pause time;
- safepoint calls, reactor ingress probes and execution-control slow entries.

Counters should be compiled behind an instrumentation feature or recorder mode with measured overhead.

## Microbenchmarks

### Calls

- bare monomorphic user method send;
- getter and zero-argument method separately;
- labeled method send;
- rest fallback;
- checked/proven call site;
- selected trait/route call;
- exact bound callable;
- polymorphic site for miss/fallback coverage.

### Arithmetic

- integer add/sub/mul;
- floor division/remainder;
- comparisons;
- overflow promotion to BigInt;
- reflected operator candidate;
- subclass override/unsupported fallback;
- mixed Int/Float exact comparison.

### Fields/components

- ordinary instance field;
- data component;
- ADT payload;
- generic data component with evidence;
- foreign/transplanted method layout guard.

### Interpreter

- tight constant/local loop with no calls;
- loop with one method call;
- same closure on two fibers at different IPs;
- exception/non-local return loop;
- controlled-execution limit path;
- reactor-active path.

### Allocation/GC

- many one-field immutable data values;
- mostly-live object graph;
- short-lived object churn;
- large few-object payload;
- forced GC with closures/fibers/world captures.

## Ticket gates

### RTO-002

Structural: ordinary warm call performs zero selector decode and zero label/layout allocation.  
Correctness: getter/method/setter/subscript/rest/labeled semantics unchanged.  
Timing: call microbench and Ecom pricing must be measured; no minimum percentage is hard-coded before evidence.

### RTO-003

Structural: immediate-int hot sites record specialized hits and generic fallback only on guard failure/overflow.  
Correctness: bilateral preference, Unsupported, override, exact integer limits and static/runtime parity.  
Timing: fiscal is the primary real-workload gate.

### RTO-004

Structural: proven selected call avoids hierarchy lookup and ordinary IC probe when guard is valid.  
Correctness: world invalidation, checked boundaries, interception, environment recipes, source-denied artifacts.  
Timing: selected-call microbench plus Ecom where such sites occur.

### RTO-005

Structural for live exact Family: selector decode/label allocation are zero on repeated calls, and valid world-guarded target-cache hits perform no hierarchy lookup.  
Structural for BoundMethod: current-world lookup remains zero; only activation cost is eligible for reduction.  
Correctness: live Family observes publication changes; frozen BoundMethod/MethodFamily snapshots remain frozen; access/viewer authority, generic evidence, errors and reentry are preserved.  
Timing: pricing is a primary gate.

### RTO-006

Structural: virtual products use scalar projection; materialized exact Data avoids redundant descriptor/layout/component mapping work.  
Correctness: Data/ProductStorage represented-slot semantics, generic specialization, ADT/foreign-layout/reflection parity.

### RTO-007

Stage A structural: source-level full `CallFrame` copy is absent while canonical IP semantics remain unchanged.  
Stage B is separately authorized only by assembly/profile evidence.  
Correctness: fibers, nested reentry, exceptions, non-local return, same-closure different-IP.

### RTO-008

First-patch structural: pure compute performs zero worker-channel probes and zero OS polls per opcode; pollable/timer polling is cadence-bound. GC and execution-control semantics remain unchanged.  
Correctness: lost-wakeup races, latency/fairness, cancellation/resource limits.

### RTO-009

Attribution gate: report existing LANG005 `Virtualize` / `Materialize(MaterializationReason)` decisions; do not claim newly implemented scalar replacement.  
Residual compact gate, if authorized: eligible in-range one-field Data uses no DataObject/ProductStorage, while out-of-range values use the canonical heap fallback.  
Correctness: compact/heap representation parity for class/type/reflection/equality/hash/`===`/patterns/serialization.

### RTO-010

Structural: a **keyed** warm IC guard does not call general `Value::class(vm)`; UNKNOWN-key values retain the slow path.  
Correctness: Some depth/specialization, keyed-vs-UNKNOWN `===`/equality/hash parity, ADT/Data cross-representation keys, class/world invalidation.

### RTO-011

Structural attribution: guest object counts, Data logical bytes and host temporary evidence reconcile. If small-arity Data buffering lands, ConstructData arity<=8 performs zero Rust Vec allocation.  
Mutation-aware no-full-scan accounting remains OPT-013 rather than an implicit RTO-011 completion requirement.  
Timing: pricing stress and dedicated churn.

## Statistical reporting

Use paired same-machine before/after runs where possible. At least five successful measured iterations for normal runtime benchmarks. Report median and min/max; add p95/p99 for pause/event-latency work. If thermal or background load creates visible drift, rerun rather than averaging incompatible regimes.

A structural win with neutral timing may still be accepted if it removes provable work and does not regress memory/latency, but it must be recorded as structural rather than measured throughput improvement.


## Evidence package required per optimization

Every RTO implementation should leave a small evidence bundle containing:

```text
manifest.md/json
before/
  raw benchmark output
  counters
  profile summary/path
after/
  raw benchmark output
  counters
  profile summary/path
correctness/
  focused test output
interpretation.md
```

The manifest should identify commit/executable/artifact hashes and feature flags.

The parent optimization workspace remains authoritative for long-term verified-improvement logs; this plan's evidence may be raw working material.

## Differential semantic testing strategy

For optimizations with a generic fallback, add a test mode or focused fixture that can force both paths.

Examples:

- RTO-003: generic bilateral vs quickened Int path;
- RTO-004: generic resolution vs selected direct target;
- RTO-006: generic descriptor lookup vs direct component;
- RTO-009: forced heap vs compact data representation;
- RTO-010: ClassId guard vs DispatchKey guard.

Compare:

- return value;
- raised error kind/payload;
- visible method/interception behavior;
- reflection where relevant;
- resulting world/heap state where observable.

This is stronger than simply running the existing suite because it proves equivalence at the optimized seam.

## Performance regression budgets

Do not impose arbitrary global percentages, but guard against local regressions.

Examples:

- RTO-002 should not materially increase artifact size or cold load time without quantified justification;
- RTO-003 guard should not slow non-numeric/operator-miss cases significantly;
- RTO-008 must include event latency, not just throughput;
- RTO-009 must include descriptor metadata/RSS, not only object count;
- RTO-010 must measure Value construction cost because embedding DispatchKey may move work from send to allocation/construction.

A local speedup that shifts larger cost elsewhere is not a win.

## Benchmark order after each patch

Run in this order:

1. focused correctness tests;
2. mechanism microbenchmark;
3. fiscal Ecom benchmark if execution-core related;
4. pricing 10k;
5. pricing 100k;
6. broader runtime suite when the focused evidence is clean.

This sequence catches correctness/obvious regressions before expensive full qualification.

## Acceptance terminology

Use these labels consistently:

- **STRUCTURAL_CONFIRMED** — intended repeated work is demonstrably removed.
- **MEASURED_IMPROVEMENT** — controlled release timing improves with correctness intact.
- **MEASURED_NEUTRAL** — structural work removed but timing is within noise.
- **MEASURED_REGRESSION** — timing/memory/latency worsens materially.
- **HYPOTHESIS_REJECTED** — measured mechanism is absent or too small to justify implementation.
- **BLOCKED** — correctness/authority question unresolved.

Do not call a structural result a throughput win.

## Cross-ticket rebaseline

After RTO-002/003/004/005/006, rerun the full counter profile before starting representation or JIT work.

The expected bottleneck order can change dramatically. The plan explicitly permits reprioritizing tickets based on this rebaseline.
