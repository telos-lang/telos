# Runtime optimization ticket register

Lifecycle follows the linked canonical ticket. Verification and result labels apply only to the scope recorded there.

## Current dependency graph

```text
opt.runtime.ecom-attribution attribution
   |
   +--> opt.call.predecoded-call-sites sparse prepared invoke sites
   |       +--> opt.call.statically-selected-direct-invoke selected callable target pool
   |       +--> opt.call.bound-exact-call-fast-path exact live Family cache
   |
   +--> opt.runtime.numeric-operator-specialization first measured numeric runtime intrinsic (RIF substrate)
   |
   +--> opt.data.component-field-access-specialization residual materialized Data projection
   +--> opt.bytecode.interpreter-frame-registerization CallFrame-copy audit
   +--> opt.runtime.safepoint-polling-fast-path reactor/safepoint service
   +--> opt.heap.ecom-allocation-gc-pressure allocation/GC attribution
             |
             +--> opt.data.compact-immutable-values residual compact Data only if justified

LANG005.C1.P2/P3 product virtualization is already COMPLETE and production-enabled.
opt.data.compact-immutable-values does not own a new scalar-replacement implementation.

opt.runtime.dispatch-key-inline-cache-guard DispatchKey is implementation-independent of opt.data.compact-immutable-values's proposed payload-packed
compact Data design, but both touch Value and should not be landed concurrently.

opt.call.predecoded-call-sites + opt.runtime.numeric-operator-specialization + opt.call.statically-selected-direct-invoke + opt.call.bound-exact-call-fast-path + stable product semantics
   +--> opt.runtime.interpreter-tiering-and-jit-readiness baseline native-tier readiness
```

## Tickets

| ID | Recommended solution | Priority | State | Main discriminator |
|---|---|---:|---|---|
| [opt.runtime.ecom-attribution](../../../../../tasks/open/opt.runtime.ecom-attribution.md) | Zero-cost-off VM/Heap counters; reuse opcode histogram; time only default builds | P0 | OPEN / PARTIAL — callable representation counts remain zero | all |
| [opt.call.predecoded-call-sites](../../../../../tasks/closed/opt.call.predecoded-call-sites.md) | Sparse `invoke_sites` pool; prepared shape + IC; remove dense per-opcode IC array | P0–P1 | CLOSED / MEASURED_VERIFIED | ordinary-call micro + Ecom |
| [opt.runtime.numeric-operator-specialization](../../../../../tasks/open/opt.runtime.numeric-operator-specialization.md) | Immediate-Int arithmetic/comparison/division lanes through RIF `TryRuntimeIntrinsic` | P0–P1 | Open / implemented; artifact and isolated microbenchmark evidence pending | fiscal |
| [opt.call.statically-selected-direct-invoke](../../../../../tasks/open/opt.call.statically-selected-direct-invoke.md) | Reuse one stable executable-callable target pool; start with trait-selected Callable | P1 | Open | selected-call micro |
| [opt.call.bound-exact-call-fast-path](../../../../../tasks/open/opt.call.bound-exact-call-fast-path.md) | If Ecom uses exact live Family: prepared shape + world-generation monomorphic target cache | P1 | Open / trace-gated | pricing |
| [opt.data.component-field-access-specialization](../../../../../tasks/open/opt.data.component-field-access-specialization.md) | First eliminate duplicate Data descriptor/layout work; prepared exact accessor only if still hot | P1 | OPEN / PARTIAL — Slice A verified; Slice B measurement-gated | pricing/fiscal |
| [opt.bytecode.interpreter-frame-registerization](../../../../../tasks/open/opt.bytecode.interpreter-frame-registerization.md) | Remove full `CallFrame` source copy first; local IP only after assembly/profile proof | P1 | Measurement-gated | tight loop/fiscal |
| [opt.runtime.safepoint-polling-fast-path](../../../../../tasks/open/opt.runtime.safepoint-polling-fast-path.md) | Event-signal worker ingress + bounded poll cadence; keep GC/control semantics explicit | P1 | Open | compute + latency |
| [opt.data.compact-immutable-values](../../../../../tasks/open/opt.data.compact-immutable-values.md) | Attribute residual LANG005 materialization after inline ProductStorage words; compact Data only if justified | P1 attr / P2 repr | Evidence-gated | pricing |
| [opt.runtime.dispatch-key-inline-cache-guard](../../../../../tasks/open/opt.runtime.dispatch-key-inline-cache-guard.md) | Reconcile live SPEC field; use bits 40–63 as unwrapped DispatchKey / wrapped Some specialization union | P1–P2 | Open / PERF004 correction required | send-heavy |
| [opt.heap.ecom-allocation-gc-pressure](../../../../../tasks/open/opt.heap.ecom-allocation-gc-pressure.md) | Finish guest/host allocation and GC attribution after small-arity stack buffers and inline ProductStorage | P1–P2 | Open / partial | pricing stress |
| [opt.runtime.interpreter-tiering-and-jit-readiness](../../../../../tasks/planned/opt.runtime.interpreter-tiering-and-jit-readiness.md) | Stabilize Tier 1; only then run a small baseline Cranelift spike | P2 | Deferred | future |

## Important corrected facts

### opt.runtime.numeric-operator-specialization uses the shared runtime-intrinsic architecture

opt.runtime.numeric-operator-specialization selects/measures the first numeric slice. Reusable operation identity, fast-shape proof, `TryRuntimeIntrinsic`, V33/V19 artifact persistence, Float expansion, and standard-library intrinsic planning live in [`runtime-intrinsics-fast-path`](../../intrinsics/README.md).

The first Int lane is a physical `ImmediateInt × ImmediateInt` optimization, not a claim that every static `Int` is immediate. LargeInt operands fall back; overflow results may promote inside the shared kernel.


### LANG005 is already implemented

The current LANG005 checkpoint records C0–C5 complete, production `ProductOptimizationMode::Enabled`, Data/Tuple/Record/Variant virtualization, allocation sinking and materialization reasons.

Any ticket that proposes "implement scalar replacement" is stale.

### Family is not BoundMethod

Current `FamilyObject` is a live publication/selector capability. `BoundMethodObject` retains a frozen binding. opt.call.bound-exact-call-fast-path may cache live Family lookup under a world-generation guard but cannot freeze it.

### Data already has direct bytecodes

`ConstructData`, `GetDataComponent` and `GetDataProductSlot` already exist. opt.data.component-field-access-specialization removes residual descriptor/layout work; it does not invent direct Data access.

### Value bits 40–63 are not free

They are `SPEC_MASK` for Some specialization when wrapped. The old PERF004 bit-allocation prose is stale. opt.runtime.dispatch-key-inline-cache-guard defines the required coexistence strategy.

## Implementation risk and first bounded patch

| Ticket | Semantic risk | First bounded patch |
|---|---|---|
| opt.runtime.ecom-attribution | low | send/operator/product/reactor counters behind feature |
| opt.call.predecoded-call-sites | medium | move ICs to sparse invoke-site pool without changing dispatch |
| opt.runtime.numeric-operator-specialization | high | one exact single-candidate numeric intrinsic; LargeInt input remains fallback |
| opt.call.statically-selected-direct-invoke | high | one trait-selected Callable target |
| opt.call.bound-exact-call-fast-path | high | trace Ecom object, then exact live-Family cache only |
| opt.data.component-field-access-specialization | low-medium | one-pass Data slot resolver, no schema change |
| opt.bytecode.interpreter-frame-registerization | low for A / high for B | eliminate whole-frame source copy |
| opt.runtime.safepoint-polling-fast-path | high concurrency risk | worker ingress signal + no-source fast path |
| opt.data.compact-immutable-values | very high representation risk | attribution only |
| opt.runtime.dispatch-key-inline-cache-guard | high representation reach | amend key/Some bit contract before IC |
| opt.heap.ecom-allocation-gc-pressure | low-medium attribution | object/descriptor allocation counters |
| opt.runtime.interpreter-tiering-and-jit-readiness | very high | no implementation until readiness gate |

## Parallelism guidance

Reasonably independent:

- opt.runtime.ecom-attribution instrumentation;
- opt.data.component-field-access-specialization Slice A one-pass Data projection;
- opt.heap.ecom-allocation-gc-pressure allocation attribution.

Avoid parallel implementation at shared seams:

- opt.call.predecoded-call-sites and opt.call.statically-selected-direct-invoke both reshape executable invocation metadata;
- opt.call.statically-selected-direct-invoke and opt.call.bound-exact-call-fast-path converge on selected activation;
- opt.bytecode.interpreter-frame-registerization and opt.runtime.safepoint-polling-fast-path modify the interpreter-loop prefix;
- opt.data.compact-immutable-values and opt.runtime.dispatch-key-inline-cache-guard both modify `Value` if residual compact Data is authorized.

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
