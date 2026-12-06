# Runtime optimization

Status: **IN PROGRESS — RTO-002 is measured and closed; RTO-001 attribution and RTO-006 follow-up remain open**\
Branch: `feat/const-data`  
Planning source audit: refreshed against `71e55f497cb1579cec48e806c7218859d6b5c00d` for the broad ticket solution audit  
Runtime-intrinsic reconciliation audit: `594637681fde50419da46848b87d3ffde8cc2a02`  
Benchmark execution artifact: `d50def8f84ef3610fbfedd7ed4a540a7db5ef9aa`  
Scope: guest execution throughput and memory only; semantic/build latency is measured separately.

Parent optimization workspace: [`docs/plans/optimization/`](../optimization/README.md)
Runtime intrinsic fast-path architecture: [`docs/plans/runtime-intrinsics-fast-path/`](../runtime-intrinsics-fast-path/README.md)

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

- [OPT-010](../../workflow/tasks/open/optimization/OPT-010-observability-and-performance-qualification.md): measurement protocol and performance qualification.
- [OPT-011](../../workflow/tasks/open/optimization/OPT-011-dispatch-route-and-family-execution.md): repeated dispatch/Family preparation.
- [OPT-012](../../workflow/tasks/open/optimization/OPT-012-interpreter-safepoints-and-execution-control.md): dispatch-loop polling and safepoints.
- [OPT-013](../../workflow/tasks/open/optimization/OPT-013-guest-heap-allocation-and-collection.md): guest heap accounting and GC pressure.
- [OPT-019](../../workflow/tasks/open/optimization/OPT-019-numeric-native-boundaries-and-value-operations.md): numeric/value preparation.
- Existing PERF001/PERF002/PERF004 and MEMM001 implementation programs remain authoritative for accepted implementation work.

When an RTO ticket becomes implementation work, link or promote it into the existing implementation program that owns the subsystem. Do not create parallel runtime mechanisms merely because the plan uses a new ticket identifier.

## Current optimization maturity

The current runtime already has important foundations:

- `vm-trace` removes per-opcode tracing from normal builds.
- Primitive dispatch avoids heap allocation for common argument counts.
- `ClosureObject.callable` is shared as `Rc<Callable>`.
- `run_until_inner` hoists the current callable and avoids a heap chase on every opcode.
- `Chunk` owns monomorphic inline-cache slots for ordinary `Invoke` sites.
- `ExecutableInvokeSite` stores those caches sparsely and carries a prepared selector/layout and call-boundary shape for warm invocations.
- `InvokeLocal`, `InvokeConst`, and other peephole-fused bytecodes remove some dispatches.
- GC is safepoint-latched rather than running from arbitrary allocation sites.

The Post-Weave ranks removed selector/layout reconstruction and dense cache storage, and bounded repeated materialized Data projection work in Slice A. Current residuals remain:

1. callable representation attribution for Ecom `apply` (RTO-001 counters currently report zero for every callable category);
2. call-site classification and dispatch-world preparation before a warm inline-cache hit;
3. general bilateral/operator machinery for common immediate numeric operations (RTO-003);
4. selected target activation and live exact Family lookup costs (RTO-004/005);
5. a prepared exact Data accessor only if Slice A's remaining cost is measurable (RTO-006);
6. whole-`CallFrame` source copying and other interpreter-loop mechanics if they survive optimized codegen (RTO-007);
7. per-opcode reactor ingress polling and controlled-execution work (RTO-008);
8. residual materialized Data after the already-enabled LANG005 optimizer;
9. `Value::class(vm)` work on keyed inline-cache guards (RTO-010);
10. guest/host allocation and GC pressure (RTO-011).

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

The first desired integer-operator fast path is deliberately narrower:

```text
semantic bilateral plan proves one exact CandidateBinding::Exact
  -> TryRuntimeIntrinsic with ImmediateInt × ImmediateInt fast shape
  -> shared exact integer kernel
  -> unchanged bilateral candidate path on representation miss
```

LargeInt operands are valid Int values but miss the first physical fast lane. Overflow from two immediate operands remains a hit and may promote to LargeInt through the shared kernel. Adaptive two-candidate or current-world/virtual quickening is later work only if this first exact-callable slice proves useful.

## Ticket register

| ID | Work | Priority | State | Primary existing owner |
|---|---|---:|---|---|
| [RTO-001](../../workflow/tasks/open/runtime-opt/RTO-001-ecom-runtime-attribution.md) | Ecom guest-runtime attribution harness and counters | P0 | OPEN / PARTIAL — callable representation attribution missing | OPT-010 |
| [RTO-002](../../workflow/tasks/closed/runtime-opt/RTO-002-predecoded-call-sites.md) | Sparse prepared invoke-site pool; move IC into per-invoke metadata | P0–P1 | CLOSED / MEASURED_VERIFIED | OPT-011 / PERF002 |
| [RTO-003](../../workflow/tasks/open/runtime-opt/RTO-003-numeric-operator-specialization.md) | Immediate-Int arithmetic, comparison, floor-division and remainder lanes through shared RIF | P0–P1 | OPEN / IMPLEMENTED; artifact and isolated microbenchmark evidence pending | OPT-019 / LANG003 / RIF |
| [RTO-004](../../workflow/tasks/open/runtime-opt/RTO-004-statically-selected-direct-invoke.md) | Shared stable executable-callable target pool; start with trait-selected Callable | P1 | OPEN | PERF002 / typed dispatch |
| [RTO-005](../../workflow/tasks/open/runtime-opt/RTO-005-bound-exact-call-fast-path.md) | Exact callable capability fast path; preserve live Family vs frozen BoundMethod | P1 | OPEN / trace-gated | OPT-011 |
| [RTO-006](../../workflow/tasks/open/runtime-opt/RTO-006-component-field-access-specialization.md) | Optimize existing Data component/product projection | P1 | OPEN / PARTIAL — Slice A verified; Slice B is measurement-gated | LANG005 / data runtime |
| [RTO-007](../../workflow/tasks/open/runtime-opt/RTO-007-interpreter-frame-registerization.md) | Remove full CallFrame copy first; local IP only after proof | P1 | OPEN / measurement-gated | PERF001 |
| [RTO-008](../../workflow/tasks/open/runtime-opt/RTO-008-safepoint-polling-fast-path.md) | Event-signal worker ingress + bounded poll cadence | P1 | OPEN | OPT-012 |
| [RTO-009](../../workflow/tasks/open/runtime-opt/RTO-009-compact-immutable-data-values.md) | Attribute residual materialization; compact Data only if justified after inline ProductStorage words | P1 attr / P2 repr | OPEN / evidence-gated | LANG005 / PERF004 |
| [RTO-010](../../workflow/tasks/open/runtime-opt/RTO-010-dispatch-key-inline-cache-guard.md) | DispatchKey sharing live SPEC field with Some specialization | P1–P2 | OPEN / representation correction required | PERF004 correction |
| [RTO-011](../../workflow/tasks/open/runtime-opt/RTO-011-ecom-allocation-gc-pressure.md) | Finish allocation/GC attribution after stack-buffer and inline ProductStorage slices | P1–P2 | OPEN / partial; attribution incomplete | OPT-013 / MEMM001 |
| [RTO-012](../../workflow/tasks/planned/runtime-opt/RTO-012-tiering-and-jit-readiness.md) | Define interpreter tiering and JIT prerequisites | P2 / deferred | DEFERRED | future PERF program |

## Recommended implementation order

**Phase 0 — evidence:** finish RTO-001 callable representation attribution. The baseline and most counters are recorded; current callable-category counts remain zero.

**Phase 1 — remove semantic reconstruction:** RTO-002A–D is closed. Continue with RTO-003 and RTO-004 where their callable/authority gates are satisfied.

**Phase 2 — make calls/accessors cheap:** trace RTO-005 and implement RTO-006B only if measurement shows residual Data projection work. LANG005 virtualization is already implemented; measure its decisions instead of reimplementing it.

**Phase 3 — reprofile whole-loop tax:** RTO-008, RTO-007 Stage A and RTO-010 only according to fresh evidence. RTO-010 first reconciles the live Some-specialization bit layout.

**Phase 4 — residual representation and memory:** RTO-011, then RTO-009 compact materialization only if existing LANG005 decisions leave a dominant one-field Data allocation stream.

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
3. [Open architectural questions](QUESTIONS.md)
4. [Canonical program map](analysis/canonical-program-map.md)
5. [Source and symbol index](analysis/source-symbol-index.md)
6. [Ecom benchmark baseline](analysis/ecom-benchmark-baseline.md)
7. [Ecom source-to-runtime traces](analysis/ecom-source-to-runtime-traces.md)
8. [Execution cost model](analysis/execution-cost-model.md)
9. [Priority model](analysis/priority-model.md)
10. [Runtime hot-path map](analysis/runtime-hot-path-map.md)
11. [Target execution model](architecture/target-execution-model.md)
12. [Call-site metadata contract](architecture/call-site-metadata-contract.md)
13. [Product optimization integration](architecture/product-optimization-integration.md)
14. [Invalidation and fallback model](architecture/invalidation-and-fallback-model.md)
15. [Implementer preflight](checkpoints/implementer-preflight.md)
16. [Implementation checkpoint sequence](checkpoints/implementation-sequence.md)
17. [Ticket register](tickets/README.md)
18. [Benchmark/verification matrix](verification/benchmark-matrix.md)
19. [Semantic invariant matrix](verification/semantic-invariant-matrix.md)
20. [Expected counter deltas](verification/expected-counter-deltas.md)
21. Individual RTO tickets in dependency order.


## Why this plan is intentionally deeper than micro-optimization

The Ecom numbers are large enough that Telos should not approach this as a sequence of isolated nanosecond cuts. The runtime has already harvested several obvious first-generation interpreter wins. The remaining opportunity is architectural: reduce how much of the language's semantic machinery must be replayed for each execution event.

A useful way to think about the current runtime is that it has three partially overlapping layers:

```text
semantic identity / authority
  -> executable metadata and bytecode
    -> generic dynamic execution machinery
```

Today the third layer still reconstructs facts that the first two layers already know. Examples include selector structure, invocation layout, exact callable identity, call-environment shape, representation descriptor, and in some cases world-relative dispatch information.

The runtime-opt program therefore follows a repeated pattern:

```text
prove once
  -> encode once
    -> validate once
      -> execute many times with a cheap guard
        -> fall back to complete generic semantics on guard failure
```

That pattern is more important than any one opcode.

## Runtime maturity model

This plan uses the following maturity model when deciding whether a ticket is worth implementing.

| Stage | Runtime behavior | Telos status |
|---|---|---|
| M0 — correctness interpreter | generic lookup/boxing/allocation for nearly every operation | surpassed |
| M1 — cached interpreter | monomorphic ICs, shared callables, fused opcodes, trace gates | substantially present |
| M2 — structured executable interpreter | predecoded sites, selected targets, cheap activation, specialization state | **primary target of RTO-002 through RTO-010** |
| M3 — representation-specialized interpreter | compact values, descriptor-specialized fields, allocation-aware execution | partial/future target |
| M4 — tiered native execution | baseline/optimizing native tiers with deoptimization | deliberately deferred |

The immediate objective is to move Telos decisively from M1 to M2. A runtime that has not completed M2 will force any JIT to rediscover exactly the same metadata and authority rules again.

## Optimization leverage by benchmark

The three initial Ecom registrations are intentionally treated as different probes rather than one aggregate score.

### Pricing

`pricingEnterpriseBatch` and `pricingStressBatch` amplify:

- exact/bound callable invocation;
- nominal data construction;
- component reads;
- ordinary integer arithmetic;
- method activation;
- dispatch cache guards;
- heap pressure from immutable domain values.

A pricing improvement can therefore come from several mechanisms. Structural counters are required to attribute it.

### Fiscal

`signedFiscalRoundingBatch` is much more useful for isolating execution-core cost. It repeatedly executes integer operators, branches, a method call, component reads and enum matching while avoiding the same stream of `Money` materialization.

If fiscal remains expensive after RTO-003/RTO-006/RTO-007, the remaining interpreter-loop and activation costs become much easier to rank.

### Cross-benchmark interpretation

A change that improves pricing but not fiscal is likely reducing object/callable/data costs. A change that improves both is more likely reducing interpreter, dispatch, frame or integer-operator overhead. A change that improves fiscal much more than pricing may reveal that pricing has become allocation-bound.

This is why the plan never treats one benchmark as the sole acceptance gate.

## Source ownership map

| Concern | Primary source seams | RTO ownership |
|---|---|---|
| ordinary send | `telos-core/src/vm/dispatch.rs::invoke_at` | 002, 004, 010 |
| call activation | `telos-core/src/vm/send.rs` selected/call-method helpers | 004, 005, 007 |
| executable call metadata | `telos-core/src/chunk.rs`, artifact prototype/capture | 002, 004 |
| Family/reference execution | `telos-core/src/vm/send.rs::activate_function`, Family helpers | 005 |
| numeric primitives | `telos-core/src/primitive/number.rs`, `int.rs` | 003 |
| data descriptors/components | `telos-core/src/data/`, chunk semantic pool, dispatch handlers | 006, 009 |
| interpreter loop | `telos-core/src/vm/dispatch.rs::run_until_inner` | 007, 008 |
| safepoints/reactor | `telos-core/src/vm/gc.rs`, reactor, execution control | 008 |
| Value representation | `telos-core/src/value/` | 009, 010 |
| guest heap | `telos-core/src/heap/mod.rs`, `vm/gc.rs` | 011 |
| future tiering | executable metadata + frame/deopt model | 012 |

## Engineering standard for an RTO implementation

An implementation is not considered complete merely because a benchmark gets faster. The implementer must be able to answer five questions:

1. **What repeated work was removed?** Name the functions/counters.
2. **Why was that work semantically redundant?** Name the compiler/runtime authority.
3. **What invalidates the fast path?** Name the generation, descriptor, target identity or other guard.
4. **What happens on invalidation?** The generic path must remain explicit.
5. **What workload proves the benefit?** Provide both structural and release timing evidence.

A ticket that cannot answer those questions remains exploratory.
