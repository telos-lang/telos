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
| RTO-G2 numeric specialization | BLOCKED on G0 ranking; existing LANG003 substrate confirmed | bilateral-bytecode/operator mix + fallback tests |
| RTO-G3 selected/direct call | BLOCKED on authority audit | exact world/invalidation contract |
| RTO-G4 exact callable capability | BLOCKED on Ecom representation trace | live Family cache semantics vs frozen BoundMethod differential |
| RTO-G5 frame/registerization | BLOCKED on G1/G3 profile | frame transition inventory |
| RTO-G6 product optimization | LANG005 P2 canonical path identified; Ecom qualification open | virtualized/materialized product counts and residual allocation |
| RTO-G7 JIT/tiering | DEFERRED | stable specialized executable IR |

## Completion criteria

The workspace is not complete when one microbenchmark gets faster. It closes when:

1. the Ecom runtime lane is reproducibly attributable;
2. generic semantics and optimized semantics have differential correctness coverage;
3. warm ordinary sends no longer reconstruct selector/layout structure;
4. common integer arithmetic avoids generic dispatch when its guards are satisfied;
5. statically proven exact calls can avoid redundant dynamic resolution;
6. live exact Families use a guarded minimal path while frozen BoundMethods retain frozen semantics;
7. interpreter-loop and safepoint overhead are measured and reduced where material;
8. LANG005 product virtualization is qualified on pricing, residual allocation/GC behavior is quantified, and further representation changes are evidence-driven;
9. performance improvements are recorded under the parent optimization evidence/log policy.


## Immediate execution sequence

The practical next work should be divided into bounded patches rather than attempting the whole runtime program at once.

### Patch A — observability contract

Implement RTO-001 counters with no intended execution behavior change. The deliverable is a reproducible report for all three Ecom registrations and the existing VM microbenchmarks.

### Patch B — executable call-site structure

Implement the smallest RTO-002 slice that makes one repeated ordinary method call execute with zero selector decode and zero invocation-layout allocation after artifact load. Preserve the generic send on misses.

This patch should deliberately avoid RTO-004 direct target selection until the structured call-site representation is stable.

### Patch C — one numeric specialization

Use RTO-001 evidence to select one fiscal-dominant operator. Implement one guarded specialization end-to-end, including invalidation/fallback tests. Do not add the full operator family at once.

### Patch D — exact selected/live callable paths

After RTO-002, independently implement:

- one compiler-selected exact call category under RTO-004;
- the Ecom exact callable capability under RTO-005 after tracing whether it is live Family or frozen BoundMethod.

Share selected activation where appropriate, but do not merge their authority semantics.

### Patch E — interpreter-core work

Reprofile before RTO-007/RTO-008. Earlier patches may change the ranking substantially.

### Patch F — product optimization and residual GC

Qualify the existing LANG005.C1.P2 scalar-replacement/allocation-sinking path on Ecom, then measure residual materialization.

Only after that evidence decide among:

- more call/escape optimization;
- residual compact materialized representation under RTO-009;
- OPT-013/RTO-011 GC/accounting work.

## Planning drift rule

This is an active branch. Before implementing any RTO ticket:

1. re-read the named source symbols;
2. record current HEAD;
3. compare against the plan's source assumptions;
4. update the ticket when the source has already implemented or invalidated an assumption.

A stale ticket should be corrected rather than mechanically executed.
