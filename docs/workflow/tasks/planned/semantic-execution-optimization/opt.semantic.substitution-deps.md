# opt.semantic.substitution-deps — Skip unaffected type subtrees and reuse certified specialization

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **6 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High potential on generic-heavy compilation**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001; coordinate opt.semantic.goal-memoization authority identities.

## Existing ownership

- [SCO-007-substitution-and-projection-rewrite-memoization](../../closed/semantic-compilation-optimization/SCO-007-substitution-and-projection-rewrite-memoization.md)
- [SBUD-006-inference-relation-projection-proof-work](../../open/semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Substitution already memoizes per top-level application and handles leaves cheaply. Nonleaf data is cloned before recursive rewriting even if its free dependencies do not intersect the substitution. Receiver specialization rebuilds environments, paths and visited sets; repeated calls may repeat this work.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/types/substitution.rs#L165-L221`](../../../../../telos-semantic/src/types/substitution.rs#L165-L221)
- [`telos-semantic/src/types/substitution.rs#L582-L655`](../../../../../telos-semantic/src/types/substitution.rs#L582-L655)
- [`telos-semantic/src/types/specialization.rs#L157-L245`](../../../../../telos-semantic/src/types/specialization.rs#L157-L245)
- [`telos-semantic/src/types/store.rs#L1596`](../../../../../telos-semantic/src/types/store.rs#L1596)

## Required target

Conservative free-binder summaries enable zero traversal for unaffected canonical subtrees. Reuse pure rewrite memos and authority-qualified owner specialization without weakening checked failure behavior.

## Implementation sequence

1. Inventory all TypeData and scoped forms, row/pack/static arguments, lambda binders, projections and checked/unchecked substitution paths. Define which dependencies are free and which depend on external authority. Count nodes visited, structural allocations, repeated environments and receiver-owner queries.
2. Introduce a compact immutable summary (closed, small set, general set, unknown). Unknown never proves disjointness. Store only if retention cost is justified; avoid scanning entire store to initialize every summary.
3. Expose substitution domain and return original TypeId before clone/traversal when exact disjointness establishes unchanged denotation. Respect checked validation obligations; a skip cannot bypass validation that would otherwise fail. Include static value binding, row tails, pack mapping and binder shadowing or conservatively fall back.
4. Reuse compatible memo across multiple top-level roots under the same immutable substitution, separating checked and unchecked results and arena/authority identity. Avoid persisting arena-local IDs.
5. Add bounded receiver-to-owner specialization reuse keyed by receiver, owner, store/hierarchy and generic-header authority. Retain original Self identity, unsaturated symbolic parameters, row-kinded forms, implicit canonical Any and invalid-template handling; cache only eligible outcomes and replay observed dependencies.
6. Measure summary build cost, cache hit cost, retained bytes and reduction in rewrite/allocation before expanding.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

Do not replace TypeStore, introduce eager global summary scans, or merge checked/unchecked cache semantics.

## Verification and acceptance

- [ ] Differential substitution across all type forms including scoped binders, static arguments, rows/packs and checked errors; unknown summaries use reference path.
- [ ] Growing closed/unaffected subtrees at fixed changed binder path does not increase visited nodes after summary availability; prove no clone on certified disjoint hit.
- [ ] Receiver projection tests for canonical Any, unrelated same-name declaration, generic superclass, unsaturated class-side receiver and invalid/cyclic hierarchy; cancellation preserved.
- [ ] Matched release generic workloads show net benefit including summary retention/build costs.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
