# RTO-012 — Define execution tiering and JIT readiness after interpreter cleanup

Priority: **P2 / deferred**  
State: **DEFERRED DESIGN**  
Depends on: RTO-002, RTO-003, RTO-004, RTO-007 and stable executable metadata.

## Purpose

Telos eventually needs native-code specialization if the goal is to approach optimizing JVM/.NET/dynamic-JIT/native runtimes on compute-heavy loops. The current Ecom benchmarks have enough interpreter-only headroom that a JIT should not be the first implementation response.

This ticket defines the prerequisites that make later native compilation tractable.

## Why not now

A JIT built before interpreter cleanup would have to rediscover or duplicate:

- selector parsing;
- invocation layout;
- call-site boundary classification;
- exact selected target identity;
- world/invalidation rules;
- numeric bilateral specialization rules;
- component representation;
- source/logical frame mapping.

That would create a second semantic execution engine.

RTO-002/RTO-004 should first make these facts explicit in the executable representation.

## Desired tier model

A possible long-term sequence:

```text
Tier 0: generic bytecode interpreter
Tier 1: quickened/specialized bytecode sites
Tier 2: baseline native compilation of hot callables/blocks
Tier 3: optimizing compilation with inlining/escape analysis
```

No tier is required merely because it appears here.

## Tier 1 prerequisites

The interpreter should already support:

- structured call sites;
- explicit specialization state;
- deoptimization/fallback IDs;
- stable behavior/world guards;
- exact selected targets;
- direct component descriptors;
- normalized numeric fast-path semantics.

Tier 1 itself should provide most of the profiling data a later JIT needs.

## Baseline compiler prerequisites

A baseline compiler must be able to lower bytecode without reimplementing semantic lookup.

Required metadata:

- stack/local layout;
- source spans;
- call-site descriptors;
- selected target IDs;
- runtime environment recipe IDs;
- safepoint/GC root maps or a conservative proven alternative;
- exception/non-local-return edges;
- fiber/yield/reentry boundaries;
- deoptimization entry back to interpreter.

## Optimizing tier opportunities

Only an optimizing tier can realistically deliver:

- inlining of `Rate.apply`, `Money.plus`, `DiscountPolicy.apply`;
- scalar replacement of `Money`;
- escape analysis;
- loop-invariant code motion;
- elimination of repeated guards;
- register allocation across bytecode operations.

This is the path toward native-runtime performance, but it requires exact invalidation and deoptimization.

## Dynamic semantics barriers

The design must model:

- method/world publication;
- interception;
- dNU;
- bilateral reflected operators;
- runtime conformance evidence;
- historical captured callable worlds;
- reflection/debug stack visibility;
- fibers and non-local return.

Do not disable these features globally to make JIT compilation easy.

## Deoptimization

Every optimized assumption must map to:

- guard;
- invalidation authority;
- logical bytecode/source position;
- reconstruction of guest stack/locals/environments;
- interpreter continuation.

RTO-007's logical/canonical frame model should be designed with this future mapping in mind, but must not become more complex solely for a hypothetical JIT.

## Candidate implementation technology

Do not choose Cranelift/LLVM/custom assembler in this planning stage. Selection depends on:

- compile latency;
- safepoint/root map support;
- deoptimization support;
- portability;
- embedding footprint;
- maintenance cost.

A future spike should compile one numeric loop and one method-call loop only after the executable metadata is ready.

## Readiness gate

RTO-012 may move from deferred to implementation only when:

1. RTO-001 and post-optimization profiles show interpreter dispatch/call overhead is still material;
2. RTO-002 structured sites are stable;
3. RTO-003 has a proven guard/fallback model;
4. RTO-004 exact target authority is explicit;
5. RTO-007 frame state can map logical execution precisely;
6. runtime correctness has a differential interpreter test suite.

## First spike success criteria

A future baseline/JIT spike must:

- run existing bytecode as semantic source of truth;
- preserve exact output/errors;
- deopt correctly after forced invalidation;
- report compile time separately from execution;
- beat the optimized interpreter on a sustained hot workload enough to justify tiering overhead.

Until then, this ticket remains architecture guidance, not an implementation mandate.
