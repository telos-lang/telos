# opt.semantic.candidate-pruning — Filter candidates by definitive cheap contradictions before solving

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **4 of 10** (architectural importance; execution order in plan)  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High for search-heavy applications; frequency unmeasured**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001; opt.semantic.candidate-index for discovery; transaction work desirable but not required for structural filtering.

## Existing ownership

- [SBUD-006-inference-relation-projection-proof-work](../../open/semantic-analysis-budget-optimization/SBUD-006-inference-relation-projection-proof-work.md)
- [SCN-004-open-world-candidate-buckets](../../open/semantic-compilation-next-wave/SCN-004-open-world-candidate-buckets.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

Contextual variant resolution probes multiple candidates and checks diagnostics/status to reject only established contradictions. Trait candidate discovery can lead to expensive head matching and proof search. A census is needed to identify already-present structural filters and avoid duplicate mechanisms.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/checker/expression.rs#L6166-L6225`](../../../../../telos-semantic/src/checker/expression.rs#L6166-L6225)
- [`telos-semantic/src/checker/context.rs#L2538-L2556`](../../../../../telos-semantic/src/checker/context.rs#L2538-L2556)
- [`telos-semantic/src/checker/call.rs`](../../../../../telos-semantic/src/checker/call.rs)
- [`telos-semantic/src/trait_dispatch.rs#L523`](../../../../../telos-semantic/src/trait_dispatch.rs#L523)

## Required target

Use cheap, sound eligibility filters before constructing inference frames or elaborating context-dependent arguments. Separate candidate discovery, definitive rejection, scheduling and normative selection.

## Implementation sequence

1. Trace production candidate discovery and selection, distinguishing contextual variant, inherent/conditional, trait and callable-route semantics. Inventory existing selector/shape/visibility/kind checks and record candidates before/after each stage.
2. Reuse canonical callable/signature and selector products to derive a descriptor for receiver family, dispatch side, labels/rest lanes, arity, required kinds and fixed contracts. Do not build a competing signature store; update descriptor with owning product.
3. First apply only definitive structural contradictions before candidate-local inference. Then apply established contract or bound contradictions using current semantic authority and exact dependencies; unresolved/blocked/dynamic/terminal is not a mismatch.
4. Preserve access checking stage, ambiguity, precedence, specificity, coherence and diagnostics. Candidate ordering can improve search but cannot change normative selection or bypass required completeness/terminal observations.
5. Share candidate-independent facts only with evidence that expected type, flow, scope and inference context do not affect them. Untyped literals, lambda and shorthand contextual elaboration remain candidate-sensitive unless certified.
6. Integrate transactional probes when available. Instrument rejects by reason, solver attempts, repeated argument visits, selected/ambiguous results and operational terminals.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No heuristic rejection, first-success selection, changed overload semantics, or blanket assumption that every generic call forks.

## Verification and acceptance

- [ ] Differential candidate set and selection tests including labels, packs, rows, kinds, generic/conditional guards, inaccessible candidates, contextual literals, GADT, ambiguity and no-match diagnostics.
- [ ] A previously viable but unproven candidate remains viable; cancellation/budget exhaustion is not interpreted as inapplicability.
- [ ] For growing definitely incompatible candidates, full speculative solves stay bounded by viable alternatives; preserve dependency observations for absent/matching additions.
- [ ] Release measurements on confirmed candidate-heavy workloads; defer additional heuristics if benefit is not material.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
