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


## Treat Tier 1 quickening as the executable-IR experiment

RTO-003 and later site specializations should be designed so Tier 1 teaches the project what native tiers would need:

- guard representation;
- invalidation;
- profile counters;
- site identity;
- generic fallback;
- source position.

This makes interpreter specialization an architectural precursor, not throwaway work.

## Hotness policy questions

A future tiered runtime must decide:

- hot callable threshold;
- hot loop/backedge threshold;
- whether counters decay;
- whether one-shot CLI programs can amortize compilation;
- code cache size/eviction.

Ecom bench loops are intentionally hot, but real Telos CLI workloads may be short-lived. Baseline/native tier compile latency therefore matters as much as peak speed.

## Baseline compiler scope

A first native tier should be deliberately unoptimizing:

```text
bytecode -> native basic blocks
stack slots -> fixed frame locations/register temporaries
calls -> runtime helper/structured call site
safepoints -> explicit calls/checks
exceptions -> runtime control transfer
```

Its purpose is to remove interpreter dispatch overhead while reusing runtime semantics.

If the baseline compiler needs its own method lookup/type inference implementation, M2 is not ready.

## Optimizing tier dependency on escape analysis

The biggest Ecom pricing opportunity beyond a fast interpreter is likely eliminating intermediate `Money` materialization entirely.

That requires:

- inlining `DiscountPolicy.apply` and `Money.plus`;
- proving Money values do not escape;
- keeping `minorUnits` scalar in registers;
- materializing only if reflection/escape/deopt requires it.

This is why RTO-009 should not become excessively complex trying to solve every possible immutable aggregate in the interpreter. Compact representation is useful, but scalar replacement has a higher ultimate ceiling.

## Deoptimization state map

For each native PC/safepoint, a future tier needs a logical map:

```text
callable/prototype
bytecode IP
operand stack values or reconstruction expressions
locals/upvalues
runtime type environment
conformance environment
home frame token / non-local return state
control-stack state
fiber identity
```

Not every machine instruction needs a full map; guards/safepoints/deopt points do.

RTO-007 should preserve enough logical frame identity to make this possible.

## GC integration options

A baseline compiler can initially use conservative/simple safepoints around:

- calls;
- backward branches;
- allocation;
- explicit runtime service.

But Telos Value roots must still be enumerated exactly enough for current GC invariants.

Technology selection should be strongly influenced by stack-map/root support.

## Code cache and world invalidation

Native code containing direct selected targets must react to world publication.

Options:

- guards at call sites;
- dependency lists and invalidation;
- both.

Historical captured-world code may remain valid under its lease even after current-world changes.

The JIT cannot use one global "invalidate everything" assumption without understanding these semantics.

## Reflection/debugging

Optimized/native execution must preserve logical stack visibility.

The runtime may expose:

- logical Telos frames rather than native helper frames;
- source spans from deopt metadata;
- inlined call information in a future optimizing tier.

This is another reason to keep semantic call-site IDs stable.

## Technology spike criteria

When the readiness gate is met, compare candidate backends on:

| Criterion | Importance |
|---|---|
| compile latency | very high for CLI |
| code quality | high |
| stack maps/GC | mandatory |
| deopt support | mandatory or implementable |
| exception/control transfer integration | high |
| platform coverage | high |
| binary footprint | material |
| maintenance complexity | material |

Do not choose solely from benchmark peak throughput.

## First spike workload

Use two functions:

1. fiscal-like integer loop with no dynamic miss;
2. monomorphic method-call loop using structured call sites.

Exclude the full Ecom app initially. The spike should prove integration and deoptimization before large workloads.


## Existing scalar-replacement work reduces JIT prerequisite pressure

LANG005 P2 already introduces an interpreter/backend-level intraprocedural product planner that can keep non-escaping products virtual in scalar frame slots.

This is strategically useful before a JIT because it establishes:

- representation-independent product semantics;
- materialization boundaries;
- optimizer-disabled differential testing;
- escape/capture/use classification.

A future optimizing tier should reuse these semantic/product concepts rather than replace them.

## JIT should generalize, not duplicate, LANG005 P2

Interpreter/backend product optimizer:

```text
intraprocedural AST/use proof
 -> scalar frame slots
 -> materialize on escape
```

Future optimizing tier:

```text
inlined/interprocedural IR
 -> escape analysis
 -> scalar registers/stack slots
 -> materialize on deopt/escape
```

The second should be a more powerful implementation of the same representation-independent rule.

This also means RTO-012 should not wait for a bespoke compact Money Value representation if scalar replacement already removes most aggregates.
