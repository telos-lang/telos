# Runtime optimization status

Status: **IN PROGRESS (`feat/const-data`, `c934dd3a5+`)**\
Updated: 2026-12-06 — Post-Weave Ranks 0–19 delivered focused implementation slices. Ranks 15–19 completed: `opt.bytecode.interpreter-frame-registerization (slice A)` (closed/reverted), `opt.call.bound-exact-call-fast-path` trace gate (deferred: 0 `FamilyObject` hits) + `InvokeAssociatedFamilyPack` zero-alloc matching, the opt.heap.ecom-allocation-gc-pressure small-arity `ConstructData` and inline `ProductStorage` slices, and opt.runtime.numeric-operator-specialization / opt.runtime.numeric-int-float-fast-paths immediate-Int phases A–C plus Phase G (`*`, `+`, `-`, comparisons, `~/`, `%`). opt.runtime.numeric-operator-specialization remains open for isolated operator and explicit artifact acceptance evidence; opt.runtime.numeric-int-float-fast-paths, opt.data.compact-immutable-values and opt.heap.ecom-allocation-gc-pressure remain open for their broader criteria. Matched Ecom release timings: `pricingEnterpriseBatch` 262.10→166.28 ms (**1.58x**), `pricingStressBatch` 2643.83→1677.84 ms (**1.58x**), `signedFiscalRoundingBatch` 165.45→90.15 ms (**1.84x**), with `route(sel=0)` and `BilateralPreferReflected=0` across Ecom. See `docs/workflow/logs/planning/optimization/program/evidence/post-weave/`.

## Current benchmark evidence

Preliminary Ecom release measurements:

- `pricingEnterpriseBatch`: 10,000 orders, 292.564 ms.
- `pricingStressBatch`: 100,000 orders, 3.134 s.
- `signedFiscalRoundingBatch`: 10,000 applications, 177.750 ms.

The prior debug/release comparison was not same-revision/same-host controlled, so it is not causal performance evidence.

Release scaling remains useful:

- pricing is approximately linear across 10k→100k;
- fiscal remains expensive without the same stream of domain Data allocation;
- runtime call/operator/interpreter costs are therefore first-order candidates, not only GC.

## Corrected source-state facts

Already implemented:

- shared `Rc<Callable>` and callable hoist in `run_until_inner`;
- compile-time `vm-trace` gating;
- `opcode-histogram`;
- monomorphic send IC;
- fused invoke superinstructions;
- safepoint-latched GC;
- LANG003 bilateral operator state machine;
- dedicated Data construction/component bytecodes;
- LANG005 C1 product scalar replacement/allocation sinking, production-enabled;
- exact executable trait selection projections;
- live Family versus frozen BoundMethod distinction.

Current residuals:

- Ecom callable representation attribution is incomplete: the opt.runtime.ecom-attribution records show zero for each callable category, including `bound`;
- call-site selector/layout decoding and dense per-instruction cache storage have been removed by opt.call.predecoded-call-sites (slice A)–D; validate the broader miss-path/artifact matrix on future changes;
- exact live Family lookup cost remains trace-gated under opt.call.bound-exact-call-fast-path;
- opt.runtime.numeric-operator-specialization immediate-Int lanes are implemented and measured in ranks 18–19; the isolated operator microbenchmark and explicit source-free/malformed-artifact acceptance evidence remain unrecorded;
- opt.data.component-field-access-specialization (slice A) bounds classification, descriptor lookup, and component mapping to one each; a second prepared-accessor slice is not justified until measured;
- interpreter frame-copy and reactor/safepoint costs remain unmeasured under opt.bytecode.interpreter-frame-registerization/008;
- execution-control allocation scans and heap mutation accounting remain open under opt.runtime.interpreter-safepoints-and-execution-control/013 and opt.heap.ecom-allocation-gc-pressure;
- the current `Value` upper 24 meta bits remain Some specialization, not free DispatchKey space; opt.runtime.dispatch-key-inline-cache-guard is open.

## Gate states

| Gate | State | Required evidence |
|---|---|---|
| G0 attribution | PARTIAL / OPEN | matched Ecom release baseline exists; identify the `apply` callable representation and complete the remaining counter acceptance |
| G1 prepared invoke sites | CLOSED / MEASURED_VERIFIED | ranks 9–10: sparse storage, prepared shape, zero warm selector/layout decode, matched Ecom results |
| G2 numeric runtime intrinsic | IMPLEMENTED / ECOM MEASURED; acceptance evidence partial | isolated operator microbenchmark + explicit source-free/malformed-artifact parity |
| G3 selected direct call | substrate exists | one trait-selected Callable through shared target pool |
| G4 exact callable capability | Ecom trace required | prove `&policy.apply(_)` runtime object and lookup cost |
| G5 frame loop | measurement-gated | assembly/profile proving full-frame/IP traffic |
| G6 product residual | PARTIAL | opt.data.component-field-access-specialization (slice A) projection bounds verified; Ecom `MaterializationReason` and remaining allocation cost still need attribution |
| G7 DispatchKey | design correction required | Some SPEC coexistence + semantic-sameness tests |
| G8 JIT | DEFERRED | stable Tier-1 executable model + residual interpreter dominance |

## Original implementation campaign and remaining work

Ranks 0–14 supersede the original Patch A and Patch B sequence, complete opt.data.component-field-access-specialization (slice A)'s Slice A, and complete opt.runtime.route-plan-publication-prevalidation. The following entries describe the remaining RTO work; use the ticket register for current state.

### Remaining opt.runtime.ecom-attribution attribution

Complete the missing callable representation attribution. The counter substrate and matched Ecom timings already exist; current `bound=0` output does not answer which capability Ecom executes.

### Completed — opt.call.predecoded-call-sites (slice A)/B/C/D

Sparse invoke sites and prepared call shape are implemented and measured; see ranks 9–10 and the achieved log.

### opt.runtime.numeric-operator-specialization / RIF immediate-Int slice

Ranks 18–19 implement and measure immediate-Int arithmetic, comparisons, floor division and remainder through the shared runtime-intrinsic substrate. LargeInt operands miss to existing bilateral code, while immediate overflow may promote through the shared kernel. opt.runtime.numeric-operator-specialization stays open until its isolated operator benchmark and explicit artifact acceptance evidence are recorded; opt.runtime.numeric-int-float-fast-paths remains open for Float kernels and its full exit criteria.

### opt.call.bound-exact-call-fast-path trace and conditional opt.data.component-field-access-specialization (slice B)

Trace the exact Ecom Family representation; if live exact, consider its guarded target cache. opt.data.component-field-access-specialization (slice A) already bounds duplicate Data projection work; implement Slice B only if fresh measurements justify it.

### Patch E — opt.call.statically-selected-direct-invoke

Take one existing trait-selected Callable through the common executable-target/selected-activation path.

### Reprofile

Do not preserve the original priority order automatically.

Choose next among:

- opt.runtime.safepoint-polling-fast-path reactor polling;
- opt.bytecode.interpreter-frame-registerization frame copy;
- opt.runtime.dispatch-key-inline-cache-guard DispatchKey;
- opt.heap.ecom-allocation-gc-pressure allocation;
- opt.data.compact-immutable-values residual compact Data.

## Completion criteria

The runtime-opt program is successful when:

1. Ecom runtime cost is reproducibly attributable;
2. warm ordinary invokes do not parse/rebuild call shape;
3. selected numeric runtime intrinsics preserve bilateral fallback and distinguish semantic Int from immediate representation;
4. compiler-selected exact calls can skip redundant resolution;
5. live Family caches remain live-world and BoundMethods remain frozen;
6. residual materialized Data access avoids duplicate descriptor work;
7. existing LANG005 virtualization decisions are measured and understood;
8. reactor/interpreter overhead is reduced only where measured;
9. any Value representation work is compatible with current Some specialization and semantic sameness;
10. results are recorded under the parent performance evidence policy.

## Drift rule

Before implementing a ticket:

1. record current HEAD;
2. re-read the named source symbols and canonical owner;
3. compare source with the ticket;
4. correct the ticket if source has already implemented or invalidated an assumption;
5. do not mechanically execute stale prose.
