# Runtime optimization ticket register

## Current dependency graph

```text
RTO-001 attribution
   |
   +--> RTO-002 sparse prepared invoke sites
   |       +--> RTO-004 selected callable target pool
   |       +--> RTO-005 exact live Family cache
   |
   +--> RTO-003 first measured numeric runtime intrinsic (RIF substrate)
   |
   +--> RTO-006 residual materialized Data projection
   +--> RTO-007 CallFrame-copy audit
   +--> RTO-008 reactor/safepoint service
   +--> RTO-011 allocation/GC attribution
             |
             +--> RTO-009 residual compact Data only if justified

LANG005.C1.P2/P3 product virtualization is already COMPLETE and production-enabled.
RTO-009 does not own a new scalar-replacement implementation.

RTO-010 DispatchKey is implementation-independent of RTO-009's proposed payload-packed
compact Data design, but both touch Value and should not be landed concurrently.

RTO-002 + RTO-003 + RTO-004 + RTO-005 + stable product semantics
   +--> RTO-012 baseline native-tier readiness
```

## Tickets

| ID | Recommended solution | Priority | State | Main discriminator |
|---|---|---:|---|---|
| [RTO-001](../../../workflow/tasks/open/runtime-opt/RTO-001-ecom-runtime-attribution.md) | Zero-cost-off VM/Heap counters; reuse opcode histogram; time only default builds | P0 | OPEN / PARTIAL — callable representation counts remain zero | all |
| [RTO-002](../../../workflow/tasks/closed/runtime-opt/RTO-002-predecoded-call-sites.md) | Sparse `invoke_sites` pool; prepared shape + IC; remove dense per-opcode IC array | P0–P1 | CLOSED / MEASURED_VERIFIED | ordinary-call micro + Ecom |
| [RTO-003](../../../workflow/tasks/open/runtime-opt/RTO-003-numeric-operator-specialization.md) | Immediate-Int arithmetic/comparison/division lanes through RIF `TryRuntimeIntrinsic` | P0–P1 | Open / implemented; artifact and isolated microbenchmark evidence pending | fiscal |
| [RTO-004](../../../workflow/tasks/open/runtime-opt/RTO-004-statically-selected-direct-invoke.md) | Reuse one stable executable-callable target pool; start with trait-selected Callable | P1 | Open | selected-call micro |
| [RTO-005](../../../workflow/tasks/open/runtime-opt/RTO-005-bound-exact-call-fast-path.md) | If Ecom uses exact live Family: prepared shape + world-generation monomorphic target cache | P1 | Open / trace-gated | pricing |
| [RTO-006](../../../workflow/tasks/open/runtime-opt/RTO-006-component-field-access-specialization.md) | First eliminate duplicate Data descriptor/layout work; prepared exact accessor only if still hot | P1 | OPEN / PARTIAL — Slice A verified; Slice B measurement-gated | pricing/fiscal |
| [RTO-007](../../../workflow/tasks/open/runtime-opt/RTO-007-interpreter-frame-registerization.md) | Remove full `CallFrame` source copy first; local IP only after assembly/profile proof | P1 | Measurement-gated | tight loop/fiscal |
| [RTO-008](../../../workflow/tasks/open/runtime-opt/RTO-008-safepoint-polling-fast-path.md) | Event-signal worker ingress + bounded poll cadence; keep GC/control semantics explicit | P1 | Open | compute + latency |
| [RTO-009](../../../workflow/tasks/open/runtime-opt/RTO-009-compact-immutable-data-values.md) | Attribute residual LANG005 materialization after inline ProductStorage words; compact Data only if justified | P1 attr / P2 repr | Evidence-gated | pricing |
| [RTO-010](../../../workflow/tasks/open/runtime-opt/RTO-010-dispatch-key-inline-cache-guard.md) | Reconcile live SPEC field; use bits 40–63 as unwrapped DispatchKey / wrapped Some specialization union | P1–P2 | Open / PERF004 correction required | send-heavy |
| [RTO-011](../../../workflow/tasks/open/runtime-opt/RTO-011-ecom-allocation-gc-pressure.md) | Finish guest/host allocation and GC attribution after small-arity stack buffers and inline ProductStorage | P1–P2 | Open / partial | pricing stress |
| [RTO-012](../../../workflow/tasks/planned/runtime-opt/RTO-012-tiering-and-jit-readiness.md) | Stabilize Tier 1; only then run a small baseline Cranelift spike | P2 | Deferred | future |

## Important corrected facts

### RTO-003 uses the shared runtime-intrinsic architecture

RTO-003 selects/measures the first numeric slice. Reusable operation identity, fast-shape proof, `TryRuntimeIntrinsic`, V33/V19 artifact persistence, Float expansion, and standard-library intrinsic planning live in [`runtime-intrinsics-fast-path`](../../runtime-intrinsics-fast-path/README.md).

The first Int lane is a physical `ImmediateInt × ImmediateInt` optimization, not a claim that every static `Int` is immediate. LargeInt operands fall back; overflow results may promote inside the shared kernel.


### LANG005 is already implemented

The current LANG005 checkpoint records C0–C5 complete, production `ProductOptimizationMode::Enabled`, Data/Tuple/Record/Variant virtualization, allocation sinking and materialization reasons.

Any ticket that proposes "implement scalar replacement" is stale.

### Family is not BoundMethod

Current `FamilyObject` is a live publication/selector capability. `BoundMethodObject` retains a frozen binding. RTO-005 may cache live Family lookup under a world-generation guard but cannot freeze it.

### Data already has direct bytecodes

`ConstructData`, `GetDataComponent` and `GetDataProductSlot` already exist. RTO-006 removes residual descriptor/layout work; it does not invent direct Data access.

### Value bits 40–63 are not free

They are `SPEC_MASK` for Some specialization when wrapped. The old PERF004 bit-allocation prose is stale. RTO-010 defines the required coexistence strategy.

## Implementation risk and first bounded patch

| Ticket | Semantic risk | First bounded patch |
|---|---|---|
| RTO-001 | low | send/operator/product/reactor counters behind feature |
| RTO-002 | medium | move ICs to sparse invoke-site pool without changing dispatch |
| RTO-003 | high | one exact single-candidate numeric intrinsic; LargeInt input remains fallback |
| RTO-004 | high | one trait-selected Callable target |
| RTO-005 | high | trace Ecom object, then exact live-Family cache only |
| RTO-006 | low-medium | one-pass Data slot resolver, no schema change |
| RTO-007 | low for A / high for B | eliminate whole-frame source copy |
| RTO-008 | high concurrency risk | worker ingress signal + no-source fast path |
| RTO-009 | very high representation risk | attribution only |
| RTO-010 | high representation reach | amend key/Some bit contract before IC |
| RTO-011 | low-medium attribution | object/descriptor allocation counters |
| RTO-012 | very high | no implementation until readiness gate |

## Parallelism guidance

Reasonably independent:

- RTO-001 instrumentation;
- RTO-006 Slice A one-pass Data projection;
- RTO-011 allocation attribution.

Avoid parallel implementation at shared seams:

- RTO-002 and RTO-004 both reshape executable invocation metadata;
- RTO-004 and RTO-005 converge on selected activation;
- RTO-007 and RTO-008 modify the interpreter-loop prefix;
- RTO-009 and RTO-010 both modify `Value` if residual compact Data is authorized.

## Ticket discipline

A ticket closes with:

- named source symbols/files;
- exact semantic authority used by the fast path;
- exact slow fallback;
- structural counters proving the intended work disappeared;
- focused correctness/differential coverage;
- controlled release measurement;
- explicit retain/revert/defer decision.

Do not retain an optimization because it is conventional. A complex structurally correct but timing-neutral patch should normally be reverted or deferred unless it is required shared infrastructure with independently justified value.
