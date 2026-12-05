# Runtime optimization

Status: **PLANNED — Ecom-driven, source-mapped, implementation not started**  
Branch: `feat/const-data`  
Planning source audit: current branch at creation time  
Benchmark execution artifact: `d50def8f84ef3610fbfedd7ed4a540a7db5ef9aa`  
Scope: guest execution throughput and memory only; semantic/build latency is measured separately.

Parent optimization workspace: [`docs/plans/optimization/`](../optimization/README.md)

## Mission

Make Telos guest execution substantially faster without weakening the language's dispatch, type, reflection, interception, numeric, capability, or world-version semantics.

The initial forcing workload is the Ecom `@bench` lane:

| Registration | Work | Preliminary release average | Derived steady-state cost |
|---|---:|---:|---:|
| `pricingEnterpriseBatch` | 10,000 orders | 292.564 ms | 29.256 µs/order |
| `pricingStressBatch` | 100,000 orders | 3.134 s | 31.340 µs/order |
| `signedFiscalRoundingBatch` | 10,000 rate applications | 177.750 ms | 17.775 µs/application |

These measurements are useful for initial architecture ranking, but they are not yet a controlled comparative baseline. The debug and release hosts came from different source revisions and the debug run overlapped a Rust compilation. This workspace therefore treats the release values as a **provisional workload fingerprint**, not as a speedup denominator.

The important signal is architectural: pricing scales approximately linearly from 10k to 100k, while the fiscal workload remains expensive despite doing mostly immediate integer work. Telos is no longer a first-cut interpreter—the tree already contains tracing gates, shared `Callable` objects, callable hoisting, primitive inline argument storage, monomorphic inline caches, and superinstructions—but ordinary execution still performs too much semantic preparation at runtime.

## Relationship to existing optimization ownership

This workspace is an **implementation decomposition**, not a second optimization authority.

It consumes and refines existing umbrella work:

- [OPT-010](../optimization/tickets/OPT-010-observability-and-performance-qualification.md): measurement protocol and performance qualification.
- [OPT-011](../optimization/tickets/OPT-011-dispatch-route-and-family-execution.md): repeated dispatch/Family preparation.
- [OPT-012](../optimization/tickets/OPT-012-interpreter-safepoints-and-execution-control.md): dispatch-loop polling and safepoints.
- [OPT-013](../optimization/tickets/OPT-013-guest-heap-allocation-and-collection.md): guest heap accounting and GC pressure.
- [OPT-019](../optimization/tickets/OPT-019-numeric-native-boundaries-and-value-operations.md): numeric/value preparation.
- Existing PERF001/PERF002/PERF004 and MEMM001 implementation programs remain authoritative for accepted implementation work.

When an RTO ticket becomes implementation work, link or promote it into the existing implementation program that owns the subsystem. Do not create parallel runtime mechanisms merely because the plan uses a new ticket identifier.

## Current optimization maturity

The current runtime already has important foundations:

- `vm-trace` removes per-opcode tracing from normal builds.
- Primitive dispatch avoids heap allocation for common argument counts.
- `ClosureObject.callable` is shared as `Rc<Callable>`.
- `run_until_inner` hoists the current callable and avoids a heap chase on every opcode.
- `Chunk` owns monomorphic inline-cache slots for ordinary `Invoke` sites.
- `InvokeLocal`, `InvokeConst`, and other peephole-fused bytecodes remove some dispatches.
- GC is safepoint-latched rather than running from arbitrary allocation sites.

The remaining runtime cost is therefore expected to come from deeper execution architecture:

1. selector decoding and invocation-layout reconstruction on ordinary calls;
2. call-site classification and dispatch-world preparation before a warm inline-cache hit;
3. general bilateral/operator machinery for common immediate numeric operations;
4. frame construction and rich method-entry machinery;
5. exact/bound Family calls that retain generic invocation machinery after acquisition;
6. component/field access through general heap/object representation;
7. per-opcode execution-control and reactor polling;
8. heap allocation for small immutable nominal values such as `Money`;
9. residual `Value::class(vm)` work on inline-cache guards;
10. guest allocation/GC pressure once the execution-core costs above are reduced.

## Optimization principles

### 1. Move invariant work out of the hot path

Anything determined by compilation, artifact admission, call-site construction, method installation, or world publication should not be rediscovered by every invocation.

### 2. Specialize by guard + fallback

Telos remains dynamic. An optimized path may assume a common case only when it carries enough runtime authority to detect invalidation and fall back to the generic semantics.

### 3. Static proof is execution evidence

Compiler-proven callable identity, receiver surface, argument shape, and selected trait/route evidence should be usable by lowering. Correctness metadata should become an optimization asset instead of being reconstructed into dynamic work.

### 4. Keep slow semantic machinery complete

The generic send, bilateral operator, interception, reflection, checked-boundary, and route machinery remain the semantic floor. Fast paths are not alternate semantics.

### 5. Measure guest execution separately

Do not mix semantic analysis, artifact construction/admission, VM bootstrap, or benchmark registration into `BENCH ns/iter`. Runtime optimization tickets must show guest-side structural or timing evidence.

### 6. Optimize the current interpreter before a JIT

A JIT should consume a clean executable IR with predecoded call sites and explicit specialization/deoptimization metadata. It should not be used to hide avoidable interpreter-level reparsing and metadata construction.

## Target steady-state execution

The desired warm ordinary-send path is conceptually:

```text
Invoke site
  -> load predecoded call-site metadata
  -> read receiver dispatch key / behavior identity
  -> compare call-site cache generation + receiver key
  -> enter selected method with minimal activation work

cache miss / invalidated guard
  -> generic Telos dispatch
  -> validate full semantics
  -> refill specialization/cache
```

The desired common integer-operator path is:

```text
generic operator site
  -> quickened guarded Int operation
  -> exact machine-width result when valid
  -> shared exact integer kernel on overflow/promotion
  -> generic bilateral dispatch when guard/authority does not apply
```

## Ticket register

| ID | Work | Priority | Primary existing owner |
|---|---|---:|---|
| [RTO-001](tickets/RTO-001-ecom-runtime-attribution.md) | Ecom guest-runtime attribution harness and counters | P0 | OPT-010 |
| [RTO-002](tickets/RTO-002-predecoded-call-sites.md) | Predecode selectors, layouts and call-site shape | P0–P1 | OPT-011 / PERF002 |
| [RTO-003](tickets/RTO-003-numeric-operator-specialization.md) | Guarded integer operator specialization / quickening | P0–P1 | OPT-019 / PERF004 |
| [RTO-004](tickets/RTO-004-statically-selected-direct-invoke.md) | Lower compiler-proven selected calls into guarded direct activation | P0–P1 | PERF002 / typed dispatch |
| [RTO-005](tickets/RTO-005-bound-exact-call-fast-path.md) | Exact bound Family/method invocation fast path | P1 | OPT-011 |
| [RTO-006](tickets/RTO-006-component-field-access-specialization.md) | Compact component/field access execution | P1 | PERF004 / data runtime |
| [RTO-007](tickets/RTO-007-interpreter-frame-registerization.md) | Registerize frame/IP state and split hot/cold activation metadata | P1 | PERF001 |
| [RTO-008](tickets/RTO-008-safepoint-polling-fast-path.md) | Cheap per-opcode safepoint/poll guard | P1 | OPT-012 |
| [RTO-009](tickets/RTO-009-compact-immutable-data-values.md) | Compact representation for eligible immutable nominal data | P1–P2 | PERF004 |
| [RTO-010](tickets/RTO-010-dispatch-key-inline-cache-guard.md) | Heap-free receiver guard for warm inline caches | P1–P2 | existing PERF004 DispatchKey plan |
| [RTO-011](tickets/RTO-011-ecom-allocation-gc-pressure.md) | Ecom allocation/GC accounting and pressure reduction | P1–P2 | OPT-013 / MEMM001 |
| [RTO-012](tickets/RTO-012-tiering-and-jit-readiness.md) | Define interpreter tiering and JIT prerequisites | P2 / deferred | future PERF program |

## Recommended implementation order

**Phase 0 — evidence:** RTO-001 first. Establish exact opcode/send/operator/frame/allocation counts for the three Ecom registrations.

**Phase 1 — remove semantic reconstruction:** RTO-002, RTO-003, RTO-004. These attack work that should not occur repeatedly in a hot loop.

**Phase 2 — make calls and accessors cheap:** RTO-005 and RTO-006, then RTO-007. This phase should reduce method-entry and field/component overhead after call-site preparation is no longer dominant.

**Phase 3 — whole-loop tax:** RTO-008 and RTO-010. These remove costs paid by every opcode/send, but should be ranked against fresh profiles rather than assumed dominant.

**Phase 4 — representation and memory:** RTO-009 and RTO-011. Compact Ecom-style nominal values and tune heap pressure only after allocation counts prove the opportunity.

**Phase 5 — tiering:** RTO-012 only after the executable representation is stable enough to serve as a JIT/baseline compiler input.

## Non-goals

- No weakening of dynamic dispatch or open-world behavior.
- No deletion of interception, `doesNotUnderstand`, bilateral fallback, checked call boundaries, or runtime conformance evidence.
- No benchmark-specific source rewrite of Ecom.
- No global method devirtualization without an invalidation/authority proof.
- No moving/generational collector solely because Ecom allocates.
- No JIT as the first response to interpreter overhead.
- No performance claim from debug builds, mixed revisions, timed compilation, or censored failures.

## Reading order

1. [Status](STATUS.md)
2. [Decisions](DECISIONS.md)
3. [Ecom benchmark baseline](analysis/ecom-benchmark-baseline.md)
4. [Runtime hot-path map](analysis/runtime-hot-path-map.md)
5. [Target execution model](architecture/target-execution-model.md)
6. [Ticket register](tickets/README.md)
7. [Benchmark/verification matrix](verification/benchmark-matrix.md)
8. Individual RTO tickets in dependency order.
