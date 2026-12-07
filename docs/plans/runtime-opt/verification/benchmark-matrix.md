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

opt.runtime.ecom-attribution should make the following attributable at minimum:

- executed bytecodes by opcode;
- adjacent opcode pairs / candidate fusion pairs;
- ordinary invoke count;
- IC hit/miss/invalidation count;
- selector decodes from hot execution;
- invocation-layout constructions/clones;
- dispatch-world captures;
- generic bilateral/operator resolutions;
- specialized immediate operator hits/fallbacks once opt.runtime.numeric-operator-specialization exists;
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

### opt.call.predecoded-call-sites

Structural: ordinary warm call performs zero selector decode and zero label/layout allocation.  
Correctness: getter/method/setter/subscript/rest/labeled semantics unchanged.  
Timing: call microbench and Ecom pricing must be measured; no minimum percentage is hard-coded before evidence.

### opt.runtime.numeric-operator-specialization

Structural: immediate-int hot sites record specialized hits and generic fallback only on guard failure/overflow.  
Correctness: bilateral preference, Unsupported, override, exact integer limits and static/runtime parity.  
Timing: fiscal is the primary real-workload gate.

### opt.call.statically-selected-direct-invoke

Structural: proven selected call avoids hierarchy lookup and ordinary IC probe when guard is valid.  
Correctness: world invalidation, checked boundaries, interception, environment recipes, source-denied artifacts.  
Timing: selected-call microbench plus Ecom where such sites occur.

### opt.call.bound-exact-call-fast-path

Structural for live exact Family: selector decode/label allocation are zero on repeated calls, and valid world-guarded target-cache hits perform no hierarchy lookup.  
Structural for BoundMethod: current-world lookup remains zero; only activation cost is eligible for reduction.  
Correctness: live Family observes publication changes; frozen BoundMethod/MethodFamily snapshots remain frozen; access/viewer authority, generic evidence, errors and reentry are preserved.  
Timing: pricing is a primary gate.

### opt.data.component-field-access-specialization

Structural: virtual products use scalar projection; materialized exact Data avoids redundant descriptor/layout/component mapping work.  
Correctness: Data/ProductStorage represented-slot semantics, generic specialization, ADT/foreign-layout/reflection parity.

### opt.bytecode.interpreter-frame-registerization

Stage A structural: source-level full `CallFrame` copy is absent while canonical IP semantics remain unchanged.  
Stage B is separately authorized only by assembly/profile evidence.  
Correctness: fibers, nested reentry, exceptions, non-local return, same-closure different-IP.

### opt.runtime.safepoint-polling-fast-path

First-patch structural: pure compute performs zero worker-channel probes and zero OS polls per opcode; pollable/timer polling is cadence-bound. GC and execution-control semantics remain unchanged.  
Correctness: lost-wakeup races, latency/fairness, cancellation/resource limits.

### opt.data.compact-immutable-values

Attribution gate: report existing LANG005 `Virtualize` / `Materialize(MaterializationReason)` decisions; do not claim newly implemented scalar replacement.  
Residual compact gate, if authorized: eligible in-range one-field Data uses no DataObject/ProductStorage, while out-of-range values use the canonical heap fallback.  
Correctness: compact/heap representation parity for class/type/reflection/equality/hash/`===`/patterns/serialization.

### opt.runtime.dispatch-key-inline-cache-guard

Structural: a **keyed** warm IC guard does not call general `Value::class(vm)`; UNKNOWN-key values retain the slow path.  
Correctness: Some depth/specialization, keyed-vs-UNKNOWN `===`/equality/hash parity, ADT/Data cross-representation keys, class/world invalidation.

### opt.heap.ecom-allocation-gc-pressure

Structural attribution: guest object counts, Data logical bytes and host temporary evidence reconcile. If small-arity Data buffering lands, ConstructData arity<=8 performs zero Rust Vec allocation.  
Mutation-aware no-full-scan accounting remains opt.heap.guest-allocation-and-collection rather than an implicit opt.heap.ecom-allocation-gc-pressure completion requirement.  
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

- opt.runtime.numeric-operator-specialization: generic bilateral vs quickened Int path;
- opt.call.statically-selected-direct-invoke: generic resolution vs selected direct target;
- opt.data.component-field-access-specialization: generic descriptor lookup vs direct component;
- opt.data.compact-immutable-values: forced heap vs compact data representation;
- opt.runtime.dispatch-key-inline-cache-guard: ClassId guard vs DispatchKey guard.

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

- opt.call.predecoded-call-sites should not materially increase artifact size or cold load time without quantified justification;
- opt.runtime.numeric-operator-specialization guard should not slow non-numeric/operator-miss cases significantly;
- opt.runtime.safepoint-polling-fast-path must include event latency, not just throughput;
- opt.data.compact-immutable-values must include descriptor metadata/RSS, not only object count;
- opt.runtime.dispatch-key-inline-cache-guard must measure Value construction cost because embedding DispatchKey may move work from send to allocation/construction.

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

After opt.call.predecoded-call-sites/003/004/005/006, rerun the full counter profile before starting representation or JIT work.

The expected bottleneck order can change dramatically. The plan explicitly permits reprioritizing tickets based on this rebaseline.
