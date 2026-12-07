# opt.semantic.candidate-index — Index conformance and trait selector lookup with complete candidate authority

State: **PLANNED / NOT AUTHORIZED**  
Priority rank: **7 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **L**  
Expected benefit: **Very high structural confidence; enables persistence**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../../plans/semantic-execution-optimization/README.md)  
Dependencies / activation: SCN-001; cold lookup slices independent of CFG; authority slice coordinates SCN-004 and SCN-002.

## Existing ownership

- [SCN-004-open-world-candidate-buckets](../../open/semantic-compilation-next-wave/SCN-004-open-world-candidate-buckets.md)
- [SCO-012-cross-process-body-proof-persistence](../../open/semantic-compilation-optimization/SCO-012-cross-process-body-proof-persistence.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

ConformanceIndex::query_exact and query_target enumerate all eligible contributions. remove/remove_source also scan. Trait dispatch enumerates all trait surfaces/members, then filters the same receiver-selector bucket inside matching trait iteration. TraitDispatchIndex already exists; its authority is not a complete index over all open-world searches.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/impls.rs#L3530-L3603`](../../../../../telos-semantic/src/impls.rs#L3530-L3603)
- [`telos-semantic/src/impls.rs#L3625-L3705`](../../../../../telos-semantic/src/impls.rs#L3625-L3705)
- [`telos-semantic/src/trait_dispatch.rs#L523-L603`](../../../../../telos-semantic/src/trait_dispatch.rs#L523-L603)
- [`telos-semantic/src/checker/context.rs#L6560`](../../../../../telos-semantic/src/checker/context.rs#L6560)
- [`telos-semantic/src/checker/context.rs#L6965`](../../../../../telos-semantic/src/checker/context.rs#L6965)
- [`telos-semantic/src/db/key.rs#L225`](../../../../../telos-semantic/src/db/key.rs#L225)

## Required target

One canonical contribution store with conservative secondary indexes, indexed requirement discovery and deterministic candidate-set products. Use the same buckets for cold search locality and exact incremental dependency authority.

## Implementation sequence

1. Census exact/target-only/selector/derived/blanket/inherited/fallback lookup, negative results, eligibility, visibility, mutation/removal and frozen-parent admission. Record candidate identities/order and matching work using old enumeration as oracle.
2. Define conservative head classification for nominal/applied families, structural rows/tuples/packs/callables, generic binders and unresolved projections; any unclassifiable head goes into an applicable fallback bucket. Never exclude a possible match. Start with by-trait and by-target indexes, then joint buckets where measured; preserve arity and canonical matcher.
3. Maintain secondary references to contribution IDs with immutable parent and local overlay, not duplicate authority. Index by source implementation/module for removal. Update/retire indexes atomically with canonical contributions; validate frozen admission and deterministic enumeration.
4. Index trait requirements by selector and dispatch side (and trait where useful); begin trait resolution from matching requirement buckets and receiver candidates; preserve inherited/derived rule discovery and all applicable fallback routes.
5. Integrate SCN-004: publish deterministic bucket fingerprints and observe every relevant bucket including empty/absent, generic/blanket and fallback buckets. Fingerprint complete candidate identities and selection-relevant guard/signature dependencies, not just winner. Retain conservative global fallback for uncertified search families.
6. Only after full differential and edit tests classify a family as certified for persistent proof/body reuse. Record number of bucket reads, candidates enumerated, head matches, proof attempts, removal visits and invalidation fanout.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No global negative cache, no first-match selection, no duplicate ConformanceIndex authority; do not force nominal indexing for unsupported heads.

## Verification and acceptance

- [ ] Old/new candidate-set, ordering, ambiguity and coherence parity across exact/generic/conditional/derived/inherited/structural and unresolved forms; explicit matching and unrelated additions/removals.
- [ ] Fixed applicable heads/selector requirements with growing unrelated contributions or traits: unrelated enumeration eliminated in certified lookup; measure index build/update/RSS overhead.
- [ ] Cold/warm dependency parity on empty bucket, matching blanket addition, guard edit, import/visibility change, removal and shadowed candidate emergence.
- [ ] SCN-004 remains canonical persistence authority; do not mark family portable until complete positive/negative observations pass.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../../plans/semantic-execution-optimization/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.
