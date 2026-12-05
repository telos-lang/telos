# Runtime optimization status

Status: **PLANNED / source-grounded**  
Implementation changes: **none in this planning workspace yet**  
Target branch: `feat/const-data`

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

- ordinary send reconstructs invocation layout/selector structure before IC;
- dense `Chunk::caches` pays IC storage for every instruction;
- exact live Family can decode shape/re-resolve target repeatedly;
- bilateral integer work may still pay multiple bytecodes/activation before primitive kernel;
- materialized Data component path can repeat descriptor/layout work;
- interpreter copies a whole `CallFrame` source record each iteration;
- reactor channel/OS ingress polling occurs at dispatch safepoint cadence;
- execution-control allocation limits periodically full-scan heap;
- current `Value` upper 24 meta bits are Some specialization, not free DispatchKey space.

## Gate states

| Gate | State | Required evidence |
|---|---|---|
| G0 attribution | OPEN | same-revision release + feature-gated structural counters |
| G1 prepared invoke sites | design now concrete | selector/layout/cell-memory counts + parity |
| G2 numeric runtime intrinsic | trace-gated | operator frequency + exact callable proof + fast representation shape + generic fallback |
| G3 selected direct call | substrate exists | one trait-selected Callable through shared target pool |
| G4 exact callable capability | Ecom trace required | prove `&policy.apply(_)` runtime object and lookup cost |
| G5 frame loop | measurement-gated | assembly/profile proving full-frame/IP traffic |
| G6 product residual | **LANG005 optimizer COMPLETE** | Ecom `MaterializationReason` + residual allocations |
| G7 DispatchKey | design correction required | Some SPEC coexistence + semantic-sameness tests |
| G8 JIT | DEFERRED | stable Tier-1 executable model + residual interpreter dominance |

## Recommended implementation campaign

### Patch A — RTO-001

Feature-gated counts only. No runtime behavior change.

### Patch B — RTO-002A/B

Move ICs into sparse invoke sites, then precompute call shape. No direct-call semantics yet.

### Patch C — RTO-003 / RIF

One highest-value exact single-candidate numeric operation through the shared runtime-intrinsic substrate. The first Int lane uses `ImmediateInt × ImmediateInt`; LargeInt operands miss to existing bilateral code, while immediate overflow may promote to LargeInt inside the shared kernel.

### Patch D — RTO-005 trace/cache and RTO-006A

Trace the exact Ecom Family representation; if live exact, add its guarded target cache. Independently eliminate duplicate Data projection work.

### Patch E — RTO-004

Take one existing trait-selected Callable through the common executable-target/selected-activation path.

### Reprofile

Do not preserve the original priority order automatically.

Choose next among:

- RTO-008 reactor polling;
- RTO-007 frame copy;
- RTO-010 DispatchKey;
- RTO-011 allocation;
- RTO-009 residual compact Data.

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
