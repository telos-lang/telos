# opt.semantic.goal-memoization — Reduce relation hit cost and share certified canonical goals

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **5 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **L–XL**  
Expected benefit: **Very high potential for repeated proofs; duplication unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001; candidate authority before open-world or persistent goals; environment identity before wider sharing.

## Existing ownership

- [SCO-003-relation-context-memoization](../../closed/semantic-compilation-optimization/SCO-003-relation-context-memoization.md)
- [SCN-009-definitive-relation-scope](../../closed/semantic-compilation-next-wave/SCN-009-definitive-relation-scope.md)
- [SCN-010-probe-local-exact-reuse](../../closed/semantic-compilation-next-wave/SCN-010-probe-local-exact-reuse.md)
- [SBUD-006-inference-relation-projection-proof-work](../../open/semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

RelationMemo and bounded ScopedRelationCache already exist. Hit lookup uses contains_key plus get; generic-evidence path owns/hashes constraints and captures dependency sets per request. Current hierarchy token is wrapper-address based; a wider cache cannot rely on pointer lifetime or hash-only equality.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/types/relation.rs#L449-L560`](../../../../../telos-semantic/src/types/relation.rs#L449-L560)
- [`telos-semantic/src/checker/context.rs#L1765-L1808`](../../../../../telos-semantic/src/checker/context.rs#L1765-L1808)
- [`telos-semantic/src/checker/context.rs#L3415-L3460`](../../../../../telos-semantic/src/checker/context.rs#L3415-L3460)
- [`telos-semantic/src/generic_evidence.rs#L1941`](../../../../../telos-semantic/src/generic_evidence.rs#L1941)

## Required target

Optimize existing hit path, define collision-resolved immutable authority, then share definitive closed goals across contexts. Canonical inference-variable goals and portable constraint responses are later gated slices, not a replacement solver.

## Implementation sequence

1. Baseline duplicate goals by authority, hit overhead, evidence clones, dependency merge costs, cache capacity and eviction. Reduce duplicate hash lookup and unnecessary environment reconstruction while preserving exact dependency replay and budget checks.
2. Define revision/lifetime-qualified hierarchy, variance, store and generic environment identity. Use structural equality/interning rather than ordinary hash as sole authority; review shared probe lifetimes and type-store overlay identities.
3. Start a bounded revision-scoped cache for closed context-independent relations. Reuse existing definitive outcome eligibility, replay all observed dependencies, exclude unresolved projections, cycles, ambiguity, budget/cancel/internal results. Validate depth/resource eligibility and no stale local proof use.
4. Extend to certified receiver projection/conformance goals only after complete positive/negative candidate authority. Distinguish pure structural substitution cache from authority-dependent normalization.
5. Measure canonicalization profitability before introducing canonical binders. First subset: ordinary inference variables under a closed environment; return certainty, constraints/substitutions, evidence and dependencies, instantiate into caller with escape checks. Keep rows/packs/kinds/static domains/rigids/existentials/GADT out until individually certified.
6. Bound memory across revisions, avoid cache poisoning by recursive provisional results; use existing query graph/persistence policy for durable products, not a parallel persistent cache authority.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No process-global pair-only cache, no storing operational terminals as false, no broad canonical solver rewrite before evidence.

## Verification and acceptance

- [ ] Cold/cache parity with hierarchy/variance/assumption/visibility changes, identical-looking local variables, collision tests, depth limits, cycles and cancellation.
- [ ] Cache hits replay exact dependency reads including negative candidate sets where applicable; no local inference identity leaks.
- [ ] Repeated identical closed goals across independent callables compute once per certified authority; measure hit overhead and memory growth.
- [ ] For canonical variable slice, distinct inference contexts receive equivalent but correctly relocated constraints; unsupported forms fall back.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
