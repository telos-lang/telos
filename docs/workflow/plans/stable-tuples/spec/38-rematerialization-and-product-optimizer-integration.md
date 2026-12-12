# Rematerialization and product optimizer integration

**Status:** Draft normative optimization architecture.
**Depends on:** 09-structural-accessor-lowering.md, 14-runtime-tuple-physical-representations.md, 15-o1-tuple-views-and-slicing.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 22-lazy-metadata-backed-reflection-tuples.md, 23-reflection-tuple-projection-fusion.md, 27-portable-checked-tuple-evidence.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md, 31-artifact-versioning-compatibility-and-publication.md, 36-virtual-product-provenance-and-scalar-replacement.md, 37-tuple-operation-fusion-and-elision.md.
**Owns:** Per-body integration, realization frontier planning, nested reconstruction, lifetime/root correctness, optional materialization caching and executable handoff. 16 owns semantic realization requirements.

## Purpose

Realization means obtaining a stable guest Value; dense materialization is only one way to realize a product. Preserve the distinction in 16. Reconstruct the already evaluated semantic product, never reevaluate its original source constructor or perform semantic checking again. Use the existing compiler, executable product recipes and VM product construction/observation kernels.

A product can be semantically complete with no aggregate allocation, and a stable aggregate can exist on only some control-flow paths. A materialization cache entry is a distinct fact: it must be valid for the particular value/version, visible subshape and executed path.

## Existing integration and limitations

| Source | Observed mechanism |
| --- | --- |
| telos-core/src/compiler/lib/product_opt.rs | reserve_virtual_binding_slots, reserve_ephemeral_virtual_slots, compile_virtual_constructor_into_slots, emit_virtual_projection, emit_virtual_materialization |
| telos-core/src/compiler/lib/mod.rs | ProductPlanner invocation and immutable local virtualization; compiler decision counters |
| telos-core/src/compiler/lib/expr.rs | GetProperty ephemeral and active projection; transparent whole-value read realizes product |
| telos-core/src/compiler/lib/state.rs | Active virtual products by head slot, per-function product plan |
| telos-core/src/compiler/lib/scope.rs | Scope cleanup prunes active virtual slot entries |
| telos-core/src/compiler/lib/match_expr.rs | Virtual exact-variant pattern path |
| telos-core/src/modules/semantic_lowering.rs | AnonymousProductConstructionLoweringSpec includes layout and RuntimeTypeRecipe; Data construction mapping |
| telos-core/src/product/mod.rs | finish_tuple, finish_tuple_from_spec, exact type materialization |
| telos-core/src/artifact/validate.rs | Receiving executable validation |
| telos-core/tests/core/compiler/product_optimization.rs | Existing exact runtime type, private factory and nested mixed-product tests |

Current emit_virtual_materialization recursively loads logical components and emits ConstructData, BuildStaticTuple or BuildStaticRecord. Data and Record use their existing mapping; Tuple iterates logical component indices. A whole unobserved Variant cannot be rematerialized through that routine. The planner currently avoids repeated whole-use and loop-sinking scenarios instead of maintaining a general path-sensitive materialization cache.

Current scalar slots are uniform Values, not an unboxed native register IR. The existing materialization_spec field is not evidence of a working general cache. Preserve existing restrictions until their replacements are independently qualified. The IASR research materialization-frontiers, materialization-cache, control-flow-analysis and memory-management-invariants documents inform the proposed extension; they are not production capability claims.

## Pass placement and authority

~~~text
Checked semantic products / canonical lowering projection
    -> existing ProductPlanner: collect candidates and checked use sites
    -> build complete provenance and constituent plans (36)
    -> compose authorized observations (37)
    -> choose representation and realization frontiers
    -> validate plan and allocate bounded compiler frame/scratch resources
    -> emit existing or explicitly versioned executable operations
    -> ordinary prototype/image validation and publication (30/31)
~~~

Planner input must be the complete admitted semantic lowering facts, including imported checked types, construction order, route/static key evidence, exact recipe, representation-sensitive components and generic environments. Do not rediscover member resolution from AST or infer a native contract from implementation text. Where required facts are unavailable, distinguish a legitimate optional optimization miss from missing mandatory checked authority. Only the former permits ordinary checked fallback.

The first implementation remains a bounded lexical body pass integrated with ProductFunctionPlan and FunctionState; no wholesale compiler rewrite. Add control-flow/value-version support incrementally where justified. Plan records are compiler-local and do not cross artifact boundaries as unchecked raw IDs.

## Complete construction and availability

Consume 36's validated path classification and 27's ordered contribution mapping. Choose the complete plan before reserving slots; source-order evaluation stores each payload at its mapped logical/physical location. A path crossing a realized child executes its remaining ordinary checked operations. Validate every required consumer and scratch/frame span before commitment, including ephemeral projection and materialized-child suffixes. No speculative partial emission followed by ordinary reevaluation.

Reserve safe storage before evaluating a virtual constructor. Evaluate all source contributions, dynamic keys and required representation initialization in their normal order; root every completed reference-bearing constituent across later evaluation/reentry. Publish the complete virtual value to the binding only after success. If construction fails, discard partial state without exposing a guest value. Do not drop effects or move an initialization/type-materialization error across an observable operation merely because allocation is delayed.

A nested child can be a scalar Value leaf or a separately virtual product, with its own semantic recipe. Materialize nested children recursively only when their particular boundary requires it. Preserve nested arity and exact runtime types, including Unit. Never flatten nested logical products into the parent type/layout.

A reference into an existing view, frame window or metadata range retains source authority and lifetime separately. A virtual scalar subset can share leaf storage without claiming that noncontiguous leaves form a dense physical product. The realization recipe enumerates the visible logical mapping or composes a stable view.

## Realization frontier selection

| Use | Preferred representation / action |
| --- | --- |
| Fixed slot or count | Consume directly from proven provider |
| Nested subshape with known consumers | Keep virtual subshape reference where valid |
| Stable root/metadata subset escaping | Realize stable view/carrier when qualified |
| Frame window escaping | Promote only if stable owned backing can be established, otherwise copy visible contents |
| Scalarized value escaping | Canonical dense construction from evaluated constituents |
| Opaque Value ABI, ordinary return/store | Realize before transfer |
| Unknown alias/capture/lifetime | Choose ordinary realization or conservative baseline |
| Unexecuted branch | No frontier solely because another branch demands a value |

At a frontier select the least costly *valid* carrier (Unit, existing Value, stable shared view, stable metadata carrier, dense root). Not every escape demands dense storage. A legacy/native ABI may require a particular physical form: use an authenticated bridge if necessary, otherwise retain baseline materialization. Do not change public semantics to simplify an ABI.

The initial one-whole-use lexical plan is acceptable if all normal paths, exceptional cleanup and storage lifetimes prove it. A single syntactic use inside a loop can execute many times; compare dynamic creation and consumption contexts. A branch-local realization does not establish a cache on the other branch. Use existing eager construction when the proof or profitability is insufficient.

## Canonical reconstruction

~~~rust
struct RealizationPlan {
    value: VirtualProductRef,
    destination: RequiredRepresentation,
    type_authority: ValidatedProductTypeAuthority,
    constituents: VisibleConstituentMapping,
    environment: ValidatedTypeEnvironment,
    placement: RealizationFrontier,
}
~~~

Conceptual fields; reuse validated anonymous-product construction and runtime type recipe infrastructure. A reconstruction has no original AST argument reevaluation. Load already evaluated constituents in the constructor's required logical/physical input order, using explicit source-to-logical mapping where applicable. Validate count, labels, lane order, layout and recipe. BuildStaticTuple uses the existing statically known finite spec; dynamically shaped windows use an admitted shape/constructor path. Do not infer a finite layout from an open type bound.

The exact runtime recipe is distinct from the original checked admission type and must survive materialization sinking, generic substitution, descriptor observation and crossing Any. A broad result cannot replace the required exact type. ValidatedProductTypeAuthority can be an already instantiated exact reference or a stable authenticated derivation/recipe sufficient to answer the required visible observations (14/24/29); it is not a mandate to eagerly intern the type. Preserve any required original construction-time validation or observable failure before sinking; if that cannot be guaranteed, retain eager construction. In the current product finalizer materialize_exact_type obtains the frame type_environment; the IASR research observes separate case environments. Sinking within the same activation may reuse the authenticated environment only when the recipe dependencies remain stable. For opened cases, escaped closures or future environment changes verify the actual dependency contract; do not assume all type recipes are frame-invariant.

Semantic type precision is not evidence for physical slot packing. Use the canonical checked runtime layout and adapter semantics, including represented Data initialization/read as required. If representation effects cannot be preserved by delayed reconstruction, keep that product materialized from its original construction boundary (36). Do not rerun initialization at each realization.

## Path-valid caching and versions

The initial implementation need not implement materialization caching. If introduced, a cache has this logical key and validity contract:

~~~rust
struct MaterializationCacheEntry {
    definition: VirtualDefinitionId,
    instance_validity: DynamicInstanceValidity,
    projection: VisibleProductProjection,
    exact_recipe: ExactProductRecipeRef,
    environment: ValidatedTypeEnvironment,
    carrier: RootedValueLocation,
    validity: PathAndLifetimeProof,
}
~~~

Cache validity includes the dynamic evaluated instance, visible subshape and stable recipe/environment, not simply a static definition ID/version, shape equality, source binding or head slot. DynamicInstanceValidity denotes a proved activation/path/iteration lifetime; it need not be a runtime counter when dominance and lifetime suffice. Every new execution of the definition invalidates or reestablishes any old carrier/constituent association. At joins, prove current instance correspondence on each predecessor; identical static IDs alone are insufficient. Immutable aliases share a value, but may demand different visible subshapes. A carrier may be reused only when definitely initialized on the executed path and its backing remains valid. Do not deduplicate unrelated values by language equality (arbitrary payloads can have identity/effects). No memoized aggregate rooted for a value that has expired or a slot reused by a different value.

For repeated use, first prefer a dominance-proven materialization site if it preserves effects and does not allocate on paths that never require a carrier. Otherwise use an explicitly validated path-local cache or retain eager baseline. Guarded/path-dependent caches and loops require separate proof and measurements. Reconstructing the same immutable Tuple twice may be semantically legal under 01/16 but can regress allocations; do not generalize to arbitrary identity-bearing objects or effectful represented Data.

Mutable reassignment, if later supported, stages the full RHS before changing binding/version. Alias to an old version retains its old constituents/backing. Join plans require every reachable predecessor to supply the demanded constituents or a valid existing Value. Use safe parallel-copy scheduling for overlapping slots. Do not attach a virtual version to a join that has a missing predecessor or incomplete construction.

## Frame lifetime, roots and unwind

Compiler-local locations must remain live across every emitted use. Persistent leaf slots and ephemeral scratch must be independently validated within frame capacity; the scope cleanup path must not leave an active product referencing reused locals. A head slot is not a lifetime proof. Use checked additions and index conversions at plan and emission boundaries.

Uniform Value leaves inherit normal VM stack rooting only while they are live in the traced range. A native local Vec<Value>, temporary drained buffer or recipe reference is not inherently rooted. For runtime-backed providers retain the source root or metadata snapshot across safepoints, guest calls, reentry and reification. Rest windows require backing-content stability as well as frame lifetime (17).

Before an escaping closure/store/return, establish a stable Value with correct tracing. Exception, nonlocal return, cancellation and frame unwinding must discard temporary reservations/virtual state and keep any already published durable values valid. No guest object may hold raw pointers to movable stack storage. A future unboxed scalar frame lane needs precise GC metadata and layout proof; leave it out of initial Tuple optimization rather than bypassing Value tracing.

## Disabled mode and emission fallback

ProductOptimizationMode::Disabled must suppress every optional product optimization, including ephemeral projection, alias virtualization, composed producer/consumer lowering and optional realization caching. This is the differential baseline, not a requirement to disable mandatory semantic refinements or canonical VM representation rules such as Unit. Distinguish compiler product optimization from runtime intrinsic quickening or separately enabled optimizations; qualify the configuration combinations used for comparisons.

Validate shape/path/provider and capacity before emitting optimized instructions or mutating compiler slot state. If optional proof fails, choose ordinary checked lowering before partial evaluation is emitted; no duplicate receiver evaluation, orphan scratch reservations or partially emitted fallback. If a speculative emitter is introduced, require an explicit compiler transaction/rollback (instructions, tables, source maps and slot state); do not assume one exists.

Use 36's child-local offsets throughout construction, scalar reads, subshape realization and mixed paths. Gate collection and consumption of ephemeral plans in Disabled mode; ensure no alternate consumer bypasses this gate. Prove that all optional plans are disabled through actual emission/operation evidence, not just a binding decision counter. Missing scalar offset is not offset zero. An ephemeral path whose result is a nested product must yield the qualified subshape/realization or fall back. A materialized leaf with a remaining checked path loads that Value and performs the ordinary suffix; it cannot be replaced with an unrelated leaf or fail compilation solely because an optional plan was selected. Preserve 37's evaluation barriers when scheduling reconstruction. Preserve existing non-Tuple Data/Record/Variant contracts and do not broaden enum virtualization until its exact realization semantics and case witness behavior are proven.

## Portable executable boundary

Serialize final validated operations, exact runtime recipes and required proof references under 27/29/30/31. Compiler-local virtual IDs, frame addresses, unvalidated shape plans and cache liveness are not portable semantic facts. Receiving validation establishes actual operand roles, coordinate provenance, layout and native result authority. Do not rely on source being available for re-validation of a portable checked operation.

Separate optimization profile and semantic identity. Optimization mode must not change canonical checked products or invalidate an independent semantic interface solely because emitted bytecode differs; executable reuse must honor the actual emitter/profile/ABI compatibility rules. A representation-sensitive attribute target or native contract change invalidates affected optimization evidence even if public signatures do not change. Verify dependency fingerprint completeness before source-free reuse; the IASR research flags attribute target identity as a provisional audit concern, not a confirmed fix.

## Qualification

Exercise single and repeated whole use, nested subshape escape, branches with and without realization, loops with fresh values, alias lifetimes, shadowing and fallback; later join/reassignment/cache tests only when those transformations are enabled. Verify exact reified generic type, distinct nested product shape, represented initialization/read effects, ordinary equality and object-bearing payload identity, return/store/capture, exception/nonlocal exit, GC stress, native reentry and window overlap. Validate frame/operand bounds and hostile recipe/certificate mutation.

Use existing enabled/disabled compiler tests plus ordinary source fixtures and source-free installation. Compare actual execution effects and errors, bytecode/control-flow structure, runtime carrier/word-buffer allocations, frame high-water and compiler planning cost. Compilation decisions are not dynamic allocation events. Materialization caching, typed scalar locals and general CFG virtualization remain optional future extensions pending correctness and profitability evidence.
