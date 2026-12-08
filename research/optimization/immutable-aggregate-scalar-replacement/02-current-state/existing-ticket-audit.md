# Existing IASR-related ticket audit — live inventory checkpoint

The task inventory was re-read from the live dirty checkout. Do not create replacement tickets for capabilities already represented here.

| Capability | Existing ticket | Current role in IASR |
|---|---|---|
| Planner/materialization attribution | T0019 opt.data.materialization-attribution | Measurement gate; distinguish rejection, rematerialization and runtime construction |
| Immutable alias propagation | T0024 opt.data.alias-propagation | Decouple semantic bindings from one physical head slot; aggregate uses by virtual value |
| Selective/lazy materialization | T0025 opt.data.lazy-materialization | Cache/state model, branch/loop sinking, represented component and GC obligations |
| Inline callable propagation | T0026 opt.data.inlined-call-scalarization | Cross exact inline regions; fresh/forwarded product results and fallback bridges |
| Mutable lexical products | T0145 opt.data.mutable-local-scalarization | Stable leaf destinations across reassignment and loops; simultaneous-update correctness |
| CFG joins | T0147 opt.data.cfg-product-joins | Same-shape edge transport and materialized incoming bridges |
| Proven native materialized lanes | T0148 opt.data.proven-native-slot-layout | Physical slot specialization only with proof; semantic Data identity remains separate |
| Materialized nested flattening | T0150 opt.data.materialized-nested-flattening | Flat backing for nested products that must remain materialized |
| Virtual capture | T0152 opt.data.virtual-capture | Leaf capture after profiling establishes captured materializations matter |
| Virtual structural operations | T0153 opt.data.virtual-structural-ops | Answer proof-safe type/sameness observations without box creation |
| Out-of-line unboxed calls | T0031 opt.call.unboxed-product-abi | Deferred specialized ABI after inline wave and re-profile |

## Sequencing already encoded by tickets

T0019 is an evidence gate for broadening materialization work. T0026 depends on optimization facts, selected direct invoke, exact inline and existing LANG005; its full Ecom target additionally requires T0145, T0024, T0025 and T0147 where applicable. T0031 is explicitly deferred until post-inline-wave profiling shows residual non-inlined exact calls dominate. T0152 and T0153 are likewise profiling-gated. T0148 depends on a stronger physical compatibility/range proof and must not infer native representation from semantic Int alone.

The external IASR research therefore does not justify new tickets for worker/wrapper, joins, alias propagation, lazy caching, mutable accumulators, represented bridges or native leaf lanes. Those concepts already have owners.

## Gap exposed by M2 source audit

The confirmed nested-offset coordinate defect is a correctness issue in existing LANG005 rather than a new optimization capability. It must be reconciled with the owning implementation/workflow before any deeper nested-product experiment is interpreted. This research does not open, activate or edit an implementation ticket.

The remaining architectural gap is not ticket count. It is evidence connecting these tickets to measured dynamic causes and establishing a shared representation-fact contract so they do not each invent incompatible shape/value/cache/leaf authorities.

## T0025 represented-component reconciliation required

The live T0025 text correctly requires canonical representation initialization when a virtual value is eventually materialized, but its current statement that projections from a logical virtual leaf are sufficient is incomplete under the live StorageRepresentation contract.

Existing representation tests prove initialize/read/write may perform observable Telos effects and read may throw. Current LANG005 can bypass initialize/read entirely for a local represented Data that remains virtual. Delaying initialize until a later whole-value boundary also changes effect timing.

Therefore T0025 remains the owner of lazy materialization, but its represented-component acceptance contract must be amended before implementation authorization. This research does not edit or activate T0025. The conservative implementation baseline is: represented Data is not eligible for effect-dropping/sinking unless equivalent adapter execution is preserved or stronger semantic authority makes those adapter effects unobservable.

## T0153 represented-component reconciliation required

T0153 correctly warns against raw represented-storage inspection, but transparent Data `===` is not automatically safe to answer from virtual logical leaves under the live runtime. Canonical exact sameness drives logical Data slot reads; represented slots invoke StorageRepresentation.read, which may have observable effects/errors.

Treat T0153 candidates in two groups:

- exact class/type facts that require no logical component read: potentially representation-safe;
- sameness/equality/hash/component-derived structural observations: representation-effect-sensitive unless read adapters are proven elidable or reproduced.

Do not promote “result is representation independent” to “operation is effect independent.”

## T0152 gains a correctness-adjacent synthetic-capture case

T0152 is currently framed as a performance extension for source closure captures because LANG005 rejects CapturedBinding. Semantic while exposes a separate case: the source AST does not contain the fallback block capture seen by ProductPlanner, but code generation later synthesizes materialized condition/body closures for deoptimization.

Current LANG005 can therefore virtualize the outer binding and later capture only its head leaf in the synthesized fallback. This is an existing soundness hazard (E010), not evidence that full virtual capture must be implemented immediately.

Recommended ownership split:

- LANG005 correctness repair: classify semantic-while synthesized fallback use as capture-equivalent and conservatively materialize/decline;
- T0152 optimization: later recover fast-path virtualization by transporting leaves or providing an explicit cold-path canonical bridge.

T0152 should eventually include compiler-synthesized deopt closures in its acceptance matrix, not only source-written closures.

## T0029 static-folding boundary

Static/const aggregate optimization is already owned by T0029.

The live compiler projects recursively evaluated static Tuple/Record/Pack/Variant/Data values into canonical runtime descriptors. `LoadStaticConstant` materializes the runtime value lazily through the declaring module and caches the result. Repeated reads therefore do not pay repeated aggregate construction.

IASR should not duplicate that evaluator/cache. The ownership split is:

- T0029: fold compile-time-known construction/calls/projections and avoid the first runtime materialization when no runtime representation is needed;
- IASR/LANG005 family: eliminate/sink dynamically constructed or dynamically propagated runtime products.

T0029 must nevertheless preserve representation-adapter effects for represented Data; the same E009 reasoning applies when a static value's runtime materialization would invoke `StorageRepresentation.initialize/read`.
