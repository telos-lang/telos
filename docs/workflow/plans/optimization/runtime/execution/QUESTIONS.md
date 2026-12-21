# Runtime optimization open questions

These questions are ordered by how strongly they affect implementation architecture. They should be answered with source/spec evidence or focused probes before the dependent optimization is considered stable.

## Resolved or narrowed by the 2026-12-05 source audit

Several questions from the first draft are no longer fully open.

### Family/BoundMethod semantics — resolved distinction, Ecom representation still to trace

Current source establishes:

- `FamilyObject` is a **live** capability; its exact authority retains selector/access/origin, not an old Method.
- Pattern Family publication leases explicitly retain a contract dependency rather than an old Method/world.
- Trait-backed exact Families retain evidence but resolve method/requirement behavior live.
- `BoundMethodObject` is a different capability that stores an exact Method/route snapshot + receiver + conformance environment.

Open remainder: confirm which representation `&policy.apply(_)` produces in the current Ecom lowering and measure its exact hot path.

### Data allocation identity — resolved for `data`

LANG005.C1.P2 explicitly relies on the governing decision that `data` may be rematerialized because allocation identity is not observable.

opt.data.compact-immutable-values therefore does not need to re-prove value identity before scalar replacement. General enum/ADT identity remains a separate semantic category.

### Existing exact-target evidence — partially resolved

Current executable metadata already contains:

- `ExecutableTraitInvocationSpec`;
- `ExecutableTraitSelectionTarget::{Callable, DataComponent}`;
- associated executable targets and caches;
- conditional target metadata.

The module-function plan also defines stable executable target-pool architecture for direct `CallFunction`.

Open remainder: choose which category is the safest first opt.call.statically-selected-direct-invoke implementation on the current branch.

### Data component direct execution — resolved existing mechanism

Current VM already has `ConstructData`, `GetDataComponent`, and `GetDataProductSlot`.

opt.data.component-field-access-specialization is about reducing descriptor/layout/mapping overhead and integrating product virtualization, not introducing direct component bytecode from scratch.


## Q1 — Which callable representation does the Ecom exact reference use, and what can be cached?

The generic semantic distinction is now known. The remaining question is specific to the Ecom lowering.

For:

```telos
let apply = &policy.apply(_)
```

capture the emitted callable-reference bytecode and runtime object variant.

If it is a live exact `Family`, determine:

- whether receiver behavior class can be retained cheaply;
- which world generation must guard a cached exact target;
- whether a route-head result needs a frozen arm view per captured world;
- which call-environment/evidence rows are retained;
- whether selector shape can be predecoded once.

If it is a `BoundMethod`, target lookup is already frozen and only activation cost remains.

Required evidence:

- disassembly;
- heap object category counter;
- Family/BoundMethod activation counter;
- method-publication differential test.

## Q2 — What invalidates a built-in numeric fast path?

opt.runtime.numeric-operator-specialization needs a precise answer to whether core numeric behavior can be:

- overridden by subclasses;
- intercepted;
- changed by world publication;
- reflected to the right operand;
- replaced at runtime for the exact core Int class.

Potential outcomes:

1. exact core Int behavior is sealed/pristine and a tag check is enough;
2. tag + world generation is required;
3. per-class behavior epoch is required;
4. only compiler-proven sacred-selector sites may specialize safely.

Do not implement quickening until one of these is established.

## Q3 — RESOLVED: do not duplicate ordinary call shape in the first portable schema

opt.call.predecoded-call-sites keeps the existing durable selector/instruction identity and reconstructs prepared base/kind/positionals/labels once during source-free materialization.

The in-memory Chunk stores the prepared shape in its sparse invoke-site pool.

Only introduce durable shape duplication if a later native/profiled tier demonstrates that load-time reconstruction itself is a material problem.

## Q4 — Which current calls already have exact target evidence?

Inventory compiler/lowering output for:

- trait-selected calls;
- associated invocations;
- conditional calls;
- data components;
- existential requirements;
- ordinary nominal calls where checker resolution is exact.

opt.call.statically-selected-direct-invoke should start with the target category that already has the cleanest stable runtime projection, not force a new proof pipeline into ordinary sends first.

## Q5 — How expensive is runtime environment materialization on real Ecom hot paths?

The current send path can materialize type and conformance environments before or during activation. opt.runtime.ecom-attribution must distinguish:

- recipe present but resolves to empty;
- non-empty environment materialization;
- reused/interned environment;
- per-call allocation/copy.

If Ecom's hot methods are closed/non-generic, direct-call work should aggressively skip empty environment machinery. If not, environment preparation may need a separate optimization sub-ticket.

## Q6 — Is call-site dispatch-world capture itself expensive?

opt.call.predecoded-call-sites does not automatically remove world capture because current-world/historical semantics are dynamic.

Measure:

- capture count;
- Arc/Rc/refcount or clone cost;
- generation read;
- whether a cheap borrowed/current handle can be used on ordinary uncaptured sites;
- whether source-range lookup is involved only for bilateral lease reuse.

Do not assume "world capture" means a large clone; inspect the actual representation.

## Q7 — How much of fiscal time is generic bilateral dispatch versus method/frame overhead?

The fiscal workload is the primary discriminator between:

- opt.runtime.numeric-operator-specialization numeric specialization;
- opt.bytecode.interpreter-frame-registerization interpreter/frame work;
- opt.runtime.safepoint-polling-fast-path polling;
- opt.data.component-field-access-specialization component reads.

Opcode/operator/frame counters should answer this before broad implementation.

## Q8 — Which Ecom Data constructions remain materialized after LANG005 P2?

The identity question is resolved for `data`: canonical product optimization may rematerialize it.

The performance question remains:

- which `Money`/policy/rate constructions are virtualized;
- which escape through call arguments/returns;
- which are forced by reflection/dynamic use;
- how many materialized allocations remain.

This is the gate for the residual compact-materialized-value part of opt.data.compact-immutable-values.

## Q9 — How is generic data evidence retained today?

For a value such as `FiscalAmount<C>`, determine where runtime type/conformance identity lives:

- data descriptor;
- object payload/side table;
- constructor environment;
- erased because behavior is monomorphically sufficient.

This decides whether compact generic data can exist without a heap sidecar.

## Q10 — RESOLVED for the current branch: no reserved meta bits exist

Current `Value.meta` is:

```text
0..7   tag
8..39  Some depth
40..63 Some specialization / SPEC_MASK
```

opt.runtime.dispatch-key-inline-cache-guard's recommended coexistence is:

- wrapped (`some_depth > 0`): bits 40–63 remain Some specialization;
- unwrapped: bits 40–63 may contain a nonzero DispatchKey, with zero meaning UNKNOWN.

opt.data.compact-immutable-values's proposed residual `CompactDataI32` packs descriptor + signed i32 into `payload` and does not consume meta bits.

Remaining open work is implementation verification of every wrapper transition and guest-visible sameness/hash behavior, not bit-budget discovery.

## Q11 — Which frame fields are truly hot?

Before splitting `CallFrame`, collect access frequency for:

- closure;
- ip;
- stack offset;
- type environment;
- conformance environment;
- source range;
- checked-return metadata;
- foreign receiver guard;
- home-frame/nonlocal-return metadata.

opt.bytecode.interpreter-frame-registerization should optimize observed cache footprint, not theoretical struct size alone.

## Q12 — What is the required reactor/cancellation latency?

opt.runtime.safepoint-polling-fast-path needs explicit latency constraints. An instruction-cadence poll can be optimized only if the replacement has a target bound for:

- worker completion;
- timers;
- pollable readiness;
- cancellation;
- scheduler fairness.

Throughput-only acceptance is insufficient.

## Q13 — What artifact compatibility policy applies to new executable metadata?

opt.call.predecoded-call-sites/opt.call.statically-selected-direct-invoke may require schema changes. Clarify whether:

- old artifacts are rejected after schema bump;
- migration is supported;
- only same-toolchain artifacts are expected;
- Universe artifacts require regeneration.

The implementation plan should include the correct compatibility work rather than assuming backward compatibility.

## Q14 — What profile threshold justifies a JIT?

opt.runtime.interpreter-tiering-and-jit-readiness should define an explicit readiness criterion, for example:

- interpreter dispatch/call activation remains a substantial profile share after M2;
- hot callables execute enough iterations to amortize compilation;
- tiering metadata is stable;
- expected speedup exceeds compile/maintenance overhead.

Until then, JIT remains a deferred architecture direction.
