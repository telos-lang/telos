# Runtime optimization status

Status: **PLANNED**  
Implementation changes: **none authorized by this planning commit**  
Target branch: `feat/const-data`

## Current evidence

The plan starts from the preliminary Ecom release measurements supplied during architecture review:

- `pricingEnterpriseBatch`: 10,000 orders, 292.564 ms average.
- `pricingStressBatch`: 100,000 orders, 3.134 s average.
- `signedFiscalRoundingBatch`: 10,000 applications, 177.750 ms average.

The same benchmark artifact was used for the reported debug/release comparison, but the hosts were not built from the same source revision and the debug run overlapped other compilation. The 10–20x observed host gap is therefore not an attributable optimization result.

The release workload still gives a useful first-order diagnosis:

- pricing scales approximately linearly from 10k to 100k;
- per-order runtime rises only about 7%, so no obvious superlinear collapse is visible;
- fiscal remains expensive despite avoiding the stream of `Money` allocations in pricing;
- runtime-core call/operator/frame overhead must therefore be investigated before blaming GC alone.

## Source-level status

Current source already contains several previously planned runtime optimizations. RTO tickets must preserve them and must not reopen completed work without new evidence:

- shared `Rc<Callable>`;
- hoisted callable in `run_until_inner`;
- `vm-trace` compile-time gating;
- inline native argument storage for common arities;
- monomorphic ordinary-send inline caches;
- fused `InvokeLocal` / `InvokeConst` and related superinstructions;
- safepoint-latched GC.

Known source-level residual work includes:

- `invoke_at` derives receiver class, invocation layout, selector structure, dispatch-world capture and special-case classification before/around the cache path;
- `invocation_layout_for_selector` and selector decode APIs reconstruct structure from encoded selector text;
- ordinary operator execution has semantic paths outside the ordinary `Invoke` IC;
- method entry retains runtime environment, checked-boundary, authority and frame machinery even when many fields are empty;
- `service_gc_safepoint` and execution control are reached at interpreter-loop cadence;
- payload-bearing domain data such as `Money` use general runtime object representation.

## Gate states

| Gate | State | Required evidence |
|---|---|---|
| RTO-G0 benchmark attribution | OPEN | Same-revision release samples + counters |
| RTO-G1 call-site structure | BLOCKED on G0 ranking, design ready | decode/layout work count and zero semantic drift |
| RTO-G2 numeric specialization | BLOCKED on G0 ranking, design ready | operator mix + fallback tests |
| RTO-G3 selected/direct call | BLOCKED on authority audit | exact world/invalidation contract |
| RTO-G4 bound exact call | BLOCKED on Family capture audit | exact historical-world semantics |
| RTO-G5 frame/registerization | BLOCKED on G1/G3 profile | frame transition inventory |
| RTO-G6 representation | BLOCKED on allocation evidence | per-object allocation/escape counts |
| RTO-G7 JIT/tiering | DEFERRED | stable specialized executable IR |

## Completion criteria

The workspace is not complete when one microbenchmark gets faster. It closes when:

1. the Ecom runtime lane is reproducibly attributable;
2. generic semantics and optimized semantics have differential correctness coverage;
3. warm ordinary sends no longer reconstruct selector/layout structure;
4. common integer arithmetic avoids generic dispatch when its guards are satisfied;
5. statically proven exact calls can avoid redundant dynamic resolution;
6. exact bound callables invoke through a minimal path;
7. interpreter-loop and safepoint overhead are measured and reduced where material;
8. pricing allocation/GC behavior is quantified and representation changes are evidence-driven;
9. performance improvements are recorded under the parent optimization evidence/log policy.
