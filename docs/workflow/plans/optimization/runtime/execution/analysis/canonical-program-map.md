# Runtime optimization canonical program map

## Purpose

The RTO workspace is a performance decomposition. It must reuse existing language/runtime programs as implementation authority.

This map records the important existing programs and how each RTO ticket should consume them.

## Bilateral operators — LANG003

Authoritative existing implementation/specification:

```text
docs/implementation/LANG003-language-semantics/
  C1-language-semantics/
    P1-iteration-patterns-bilateral-operators-and-comparison-semantics.md

telos-core/src/compiler/lib/expr.rs
telos-core/src/bytecode.rs
telos-core/src/vm/dispatch.rs
```

Current architecture already includes:

- compiler classification of bilateral operators;
- direct/reflected candidates;
- `BilateralPreferReflected`;
- `TryInvokeExact`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- semantic `bilateral_plans` that can prove one candidate non-executable and remove it;
- `ArmBilateralCandidate` for candidates requiring a source frame/evidence.

**RTO consequence:** opt.runtime.numeric-operator-specialization is not "implement bilateral dispatch." It is "specialize the already-lowered bilateral state machine for hot exact numeric cases."

The first implementation must profile emitted bilateral bytecodes and determine which part remains dominant:

```text
preference probe?
TryInvokeExact lookup?
source-frame ArmBilateralCandidate?
ordinary Invoke selected candidate?
native Number activation?
interpreter dispatch count?
```

## Data/product representation — LANG005

Authoritative programs:

```text
docs/implementation/LANG005/LANG005.C1-data-and-unified-products/
  LANG005.C1.P1-first-class-data-and-unified-product-enum-representation-plan.md
  LANG005.C1.P2-representation-aware-product-optimizer-scalar-replacement-plan.md

telos-core/src/data.rs
telos-core/src/product/
telos-core/src/vm/data.rs
```

Current runtime already has:

- `RuntimeDataDescriptorId`;
- `RuntimeDataDescriptor`;
- semantic owner;
- behavior class;
- exact runtime type;
- `ProductLayoutId`;
- declaration-component → specialization-slot mapping;
- represented physical slots;
- `ProductStorage`;
- descriptor interning by declaration/exact type;
- nullary `Value::data_singleton`;
- exact component and product-slot access.

LANG005 C1 checkpoint records the product optimizer **complete and production-enabled**:

> non-escaping products remain logical/scalar in Value frame slots and materialize through ProductLayout/ProductStorage only when required.

It explicitly relies on TDR-0081 forbidding observable allocation identity for `data`.

**RTO consequence:**

- opt.runtime.ecom-attribution/opt.data.compact-immutable-values count existing `Virtualize` / `Materialize(MaterializationReason)` decisions; they do not implement a second scalar-replacement pass.
- opt.data.component-field-access-specialization optimizes only residual materialized descriptor/storage projection.
- opt.data.compact-immutable-values may add a compact materialized representation only after remaining allocation is measured.

## Direct statically selected calls — callable/module function program

Existing architectural precedent:

```text
docs/implementation-spec/type-system-and-callables/plans/P3-module-functions.md
```

T6 defines:

- stable portable target identity using stable module/callable refs;
- executable target pool;
- compact `CallFunction` operand;
- no raw runtime method index in durable bytecode;
- hidden implementation receiver;
- exact selected Method activation seam;
- no selector lookup/method-table lookup/export lookup/Family creation per call;
- source-free artifact reconstruction.

**RTO consequence:** opt.call.statically-selected-direct-invoke should generalize/reuse this architecture for other exact selected call categories. It should not invent a second "direct target pool" abstraction if `CallFunction` lands first.

The key reusable concepts are:

```text
stable semantic identity
 -> executable target pool
 -> materialized Method cache
 -> selected activation seam
```

## Source-free executable semantics — ARTF001/PERF003

Existing artifact work establishes several critical rules:

- executable semantic side tables must survive source-free materialization;
- runtime projections contain exact selected callable/data-component targets rather than checker proof state;
- portable recipes use stable identity;
- runtime caches are rebuilt fresh;
- no source fallback is allowed;
- validation precedes execution authority.

**RTO consequence:** opt.call.predecoded-call-sites/opt.call.statically-selected-direct-invoke/opt.data.component-field-access-specialization metadata must be portable or deterministically reconstructed. Any optimization that only exists in the source-built VM is incomplete.

## Dispatch/value representation — PERF004

Existing authority contains the DispatchKey concept, but its historical bit-allocation assumption is stale.

Current `Value.meta` uses bits 40–63 as `SPEC_MASK` for Some specialization and has no free reserved bits.

**RTO consequence:** opt.runtime.dispatch-key-inline-cache-guard retains PERF004's behavior-key concept but must amend its physical layout: SPEC is Some specialization while wrapped and may hold DispatchKey only while unwrapped. DispatchKey is non-semantic metadata and must not affect `===`/equality/hash.

## Interpreter and runtime execution — PERF001/PERF002/PERF003

Existing achieved/runtime work already includes:

- callable hoisting;
- tracing gates;
- inline caches;
- primitive argument storage;
- superinstructions;
- historical profiling and interpreter hot-path analysis.

**RTO consequence:** opt.bytecode.interpreter-frame-registerization/opt.runtime.safepoint-polling-fast-path must remeasure the current branch before implementing historical proposals.

## Garbage collection — MEMM001 / opt.heap.guest-allocation-and-collection

MEMM001 owns GC correctness/rooting. opt.heap.guest-allocation-and-collection owns logical byte accounting and proportional pressure.

**RTO consequence:** opt.heap.ecom-allocation-gc-pressure provides Ecom attribution and ranking. It must not introduce an unreviewed collector architecture inside the RTO workspace.

## Ownership matrix

| RTO | Canonical owner / precedent | RTO-specific role |
|---|---|---|
| 001 | opt.runtime.observability-and-performance-qualification / observability | Ecom execution attribution |
| 002 | PERF002 + artifact executable model | structured call-site projection |
| 003 | LANG003 + PERF004/opt.runtime.numeric-native-boundaries-and-value-operations | specialize existing bilateral execution |
| 004 | callable P3 `CallFunction`, typed dispatch | general exact selected execution |
| 005 | Family/callable semantics + opt.runtime.dispatch-route-and-family-execution | exact bound capability steady-state |
| 006 | LANG005 P1/P2 | direct/virtual component projection |
| 007 | PERF001 | current frame/IP cost |
| 008 | opt.runtime.interpreter-safepoints-and-execution-control | current polling/safepoint cost |
| 009 | completed LANG005 optimizer + PERF004 only for residual materialized representation | attribute materialization; compact residual one-field Data only if justified |
| 010 | PERF004 C1 | cheap dispatch guard |
| 011 | opt.heap.guest-allocation-and-collection + MEMM001 | Ecom allocation/GC attribution |
| 012 | future PERF | tiering after structured interpreter |
