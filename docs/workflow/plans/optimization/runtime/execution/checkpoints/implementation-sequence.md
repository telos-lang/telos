# Runtime optimization implementation sequence

This sequence selects bounded patches. It does not supersede canonical PERF/LANG/MEMM lifecycle documents.

## Checkpoint 0 — attribution

Ticket: [opt.runtime.ecom-attribution](../../../../../tasks/open/opt.runtime.ecom-attribution.md).

Deliver:

- same-revision default release timing;
- separate counter-enabled structural run;
- opcode/send/operator/Family/product/frame/reactor/allocation counters;
- LANG005 `MaterializationReason` report.

Exit: dominant pricing and fiscal mechanisms are explainable.

## Checkpoint 1A — sparse invoke-site storage

Ticket: [opt.call.predecoded-call-sites](../../../../../tasks/closed/opt.call.predecoded-call-sites.md) (slice A).

Implement:

1. `invoke_site_for_ip` compact index;
2. sparse `invoke_sites` pool;
3. move `InlineCache` from dense per-instruction array into invoke site;
4. teach superinstruction fusion to relocate one site index;
5. keep dispatch semantics unchanged.

Exit:

- no duplicate/executable cache after fusion;
- chunk memory does not regress and normally improves;
- ordinary sends behave identically.

## Checkpoint 1B — prepared invocation shape

Ticket: [opt.call.predecoded-call-sites](../../../../../tasks/closed/opt.call.predecoded-call-sites.md) (slice B)/C.

Implement:

1. predecode selector base/kind/labels once;
2. reconstruct at artifact materialization from existing durable selector/instruction;
3. attach existing send boundary/environment reference to site;
4. change hot helpers to borrow the site/boundary;
5. remove warm selector/layout reconstruction.

Exit: fixed warm call has zero selector decode/layout allocation.

Do **not** add redundant portable shape fields unless later evidence requires them.

## Checkpoint 2 — first numeric runtime intrinsic

Ticket: [opt.runtime.numeric-operator-specialization](../../../../../tasks/open/opt.runtime.numeric-operator-specialization.md).

Select one high-count operator whose semantic plan gives one exact `CandidateBinding::Exact` candidate.

Implement it through the shared RIF substrate:

1. publish exact runtime-intrinsic eligibility;
2. use `TryRuntimeIntrinsic` with the first `ImmediateInt × ImmediateInt` fast shape;
3. reuse the canonical numeric helper;
4. branch on representation miss to the unchanged bilateral candidate path;
5. preserve LargeInt inputs as generic Int semantics; overflow results may promote inside the intrinsic hit.

Exit:

- expected bilateral/lookup/activation counts disappear on hit;
- LargeInt/representation misses execute unchanged generic semantics;
- no artificial world-generation lookup is added for `CandidateBinding::Exact`;
- release timing is beneficial or the patch is reconsidered.

## Checkpoint 3 — Ecom exact callable

Ticket: [opt.call.bound-exact-call-fast-path](../../../../../tasks/open/opt.call.bound-exact-call-fast-path.md).

First trace `&policy.apply(_)`.

If it is an exact live Family:

1. own/share prepared shape at acquisition;
2. add Family-local `{method, world_generation}` cache;
3. exact fast path reads heap cache before cloning broad Family state;
4. route heads re-associate with captured world's frozen arms;
5. generation mismatch runs existing resolver/refills.

If it is already a BoundMethod, do not implement the Family cache for Ecom; re-rank from measured BoundMethod activation cost.

## Checkpoint 4 — Data projection

Ticket: [opt.data.component-field-access-specialization](../../../../../tasks/open/opt.data.component-field-access-specialization.md) (slice A).

Refactor materialized Data component resolution to classify/lookup/map once.

Exit: one classification/descriptor/component mapping per generic materialized read.

Only authorize opt.data.component-field-access-specialization (slice B) prepared exact accessor if that residual remains hot.

## Checkpoint 5 — selected callable pool

Ticket: [opt.call.statically-selected-direct-invoke](../../../../../tasks/open/opt.call.statically-selected-direct-invoke.md).

Start with `ExecutableTraitSelectionTarget::Callable`.

Reuse/generalize stable executable target pool + lazy VM cache + selected activation.

Exit: no ordinary hierarchy/IC for that category; source-free artifact parity.

## Checkpoint 6 — full reprofile

Repeat Checkpoint 0.

Re-rank:

- interpreter frame copy;
- reactor/safepoint work;
- receiver-class IC guard;
- host/guest allocation;
- residual Data materialization.

## Checkpoint 7A — reactor ingress

Ticket: [opt.runtime.safepoint-polling-fast-path](../../../../../tasks/open/opt.runtime.safepoint-polling-fast-path.md).

First patch:

- worker/external ingress signal;
- no-source/worker-only fast path;
- bounded poll cadence for timer/pollable sources;
- no execution-control semantic change.

Only later remove allocation-limit scans after opt.heap.guest-allocation-and-collection continuous byte accounting is correct.

## Checkpoint 7B — CallFrame source copy

Ticket: [opt.bytecode.interpreter-frame-registerization](../../../../../tasks/open/opt.bytecode.interpreter-frame-registerization.md) Stage A.

Read only closure/IP/stack offset/generation instead of copying whole frame.

Inspect assembly and timing.

Do not localize IP unless evidence remains after opt.runtime.safepoint-polling-fast-path.

## Checkpoint 7C — DispatchKey substrate

Ticket: [opt.runtime.dispatch-key-inline-cache-guard](../../../../../tasks/open/opt.runtime.dispatch-key-inline-cache-guard.md).

Before IC changes:

1. amend stale PERF004 bit assumption;
2. implement depth-discriminated SPEC/DispatchKey contract;
3. mask non-semantic key metadata from `===`;
4. add class key allocator;
5. key selected construction paths.

Then switch sparse invoke-site IC to key guard with UNKNOWN fallback.

## Checkpoint 8 — residual allocation

Ticket: [opt.heap.ecom-allocation-gc-pressure](../../../../../tasks/open/opt.heap.ecom-allocation-gc-pressure.md).

Measure guest Data and Rust host temporaries.

If hot, first remove small-arity Data constructor Vec temporaries.

Coordinate opt.heap.guest-allocation-and-collection before collector redesign.

## Checkpoint 9 — residual compact Data

Ticket: [opt.data.compact-immutable-values](../../../../../tasks/open/opt.data.compact-immutable-values.md).

Only if materialized one-field Data still dominates:

- descriptor eligibility;
- `CompactDataI32` payload = descriptor u32 + signed i32;
- heap fallback out of range;
- representation-independent semantic parity.

If evidence does not support it, close/defer.

## Checkpoint 10 — native tier review

Ticket: [opt.runtime.interpreter-tiering-and-jit-readiness](../../../../../tasks/planned/opt.runtime.interpreter-tiering-and-jit-readiness.md).

Only after Tier-1 metadata and guards stabilize and interpreter overhead remains material.

First experiment: two-function baseline Cranelift spike, not full Ecom and not optimizing JIT.
