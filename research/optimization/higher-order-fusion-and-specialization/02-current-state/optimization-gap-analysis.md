# HOF optimization gap analysis

Checkpoint 2026-12-08, corrected after advisory-domain audit.

## Present already

Telos has stable callable identity, selected callable projections, a bounded advisory Callable/Union shape domain (union cap 8), advisory budgets/status, canonical selected activation, full Block/Closure/upvalue semantics, lazy Iter adapters, source-specific iterators, and existing T0070/T0022/T0047/IASR work.

## Gap 1 - block/callback identity injection

The advisory domain can represent exact and finite callable sets, but advisory analysis currently maps Expr::Block to Unknown after analyzing its body.

The checker types/capture-checks block bodies and compiler lowering later creates a fresh <closure> callable template. The current audit has not found a stable nested block CallableId published at the advisory expression site.

The first HOF analysis task is therefore identity bridging into the existing advisory flow, not a new target-set domain.

## Gap 2 - propagation and optimization authority

Branches/locals/products must retain bounded callable alternatives where legal. Advisory evidence is non-formal; HOF needs a fail-closed admission rule for confidence/origin/status rather than treating every advisory fact as semantic proof.

## Gap 3 - environment eliminability

No general product classifies whether shared upvalue cells, home frame, lexical/super/intrinsic context, runtime type env, conformance env, closure identity or block identity may be omitted.

## Gap 4 - artifact persistence

Advisory facts are not currently imported from artifacts; general callable bodies are open-world; only restricted static-callable programs persist.

## Gap 5 - lazy Iter representation elimination

Pipelines already have one logical traversal but still expose adapter objects, nested next activation, Option protocol and callback Blocks. Try consumer-passing/direct terminal specialization first. Keep a compiler-only Yield/Skip/Done lowering as fallback candidate if pull recursion obstructs simplification.

## Gap 6 - eager deforestation

Direct collection operations are intentionally eager. Separate semantic proof is required before removing materialization.

## Gap 7 - measurement

E001/E002 are prepared but not executed because no provenance-qualified current executable was available.

## Priority

1. finish block identity/advisory propagation audit;
2. obtain E001/E002 structural baselines;
3. prototype bounded exact callback propagation;
4. use E006-E010 to choose consumer-passing versus internal Step;
5. only then address eager deforestation.
