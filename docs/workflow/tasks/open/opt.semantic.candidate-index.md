---
ticket_code: T0136
---

# opt.semantic.candidate-index — Index conformance and trait selector lookup with complete candidate authority

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/impls.rs::ConformanceIndex shares a parent overlay; trait_dispatch.rs::resolve_trait_candidates uses discovery indexes.

**Remaining** Compare indexed and reference candidate sets for exact, generic, inherited and empty buckets. Test additions/removals and persistence invalidation with unrelated populations held independently variable.

**Recorded evidence** [Historical focused record](../../logs/opt/2026-12-07-semantic-candidate-index-and-selector-buckets.md) covers the scoped implementation. Its results were not rerun during this review.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority rank: **7 of 10** (architectural importance; execution order in plan)  
Priority: **P0**  
Estimated effort: **L**  
Expected benefit: **Very high structural confidence; enables persistence**  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff` (`feat/const-data`, 2026-12-07)  
Plan: [semantic-execution-optimization](../../plans/optimization/semantic/execution/README.md)<br>
Dependencies / activation: opt.compile.qualification-baseline; cold lookup slices independent of CFG; authority slice coordinates opt.semantic.open-world-candidate-buckets and opt.compile.pre-provider-query-gates.

## Existing ownership

- [opt.semantic.open-world-candidate-buckets](opt.semantic.open-world-candidate-buckets.md)
- [opt.semantic.cross-process-body-proof-persistence](opt.semantic.cross-process-body-proof-persistence.md)

This ticket is a coordinated execution slice, not a replacement specification or independent closure authority. Reconcile the owning ticket(s) at implementation HEAD; do not duplicate already-landed infrastructure.

## Current source state

The 2026-12-07 slice added layered conformance indexes and selector requirement buckets, with focused differential and scaling checks. The candidate catalog remains session-only; persistent authority, the full edit matrix, package qualification, and release timing remain outstanding.

Source anchors (verify at implementation HEAD):

- [`telos-semantic/src/impls.rs#L3530-L3603`](../../../../telos-semantic/src/impls.rs#L3530-L3603)
- [`telos-semantic/src/impls.rs#L3625-L3705`](../../../../telos-semantic/src/impls.rs#L3625-L3705)
- [`telos-semantic/src/trait_dispatch.rs#L523-L603`](../../../../telos-semantic/src/trait_dispatch.rs#L523-L603)
- [`telos-semantic/src/checker/context.rs#L6560`](../../../../telos-semantic/src/checker/context.rs#L6560)
- [`telos-semantic/src/checker/context.rs#L6965`](../../../../telos-semantic/src/checker/context.rs#L6965)
- [`telos-semantic/src/db/key.rs#L225`](../../../../telos-semantic/src/db/key.rs#L225)

## Required target

One canonical contribution store with conservative secondary indexes, indexed requirement discovery and deterministic candidate-set products. Use the same buckets for cold search locality and exact incremental dependency authority.

## Implementation sequence

1. Census exact/target-only/selector/derived/blanket/inherited/fallback lookup, negative results, eligibility, visibility, mutation/removal and frozen-parent admission. Record candidate identities/order and matching work using old enumeration as oracle.
2. Define conservative head classification for nominal/applied families, structural rows/tuples/packs/callables, generic binders and unresolved projections; any unclassifiable head goes into an applicable fallback bucket. Never exclude a possible match. Start with by-trait and by-target indexes, then joint buckets where measured; preserve arity and canonical matcher.
3. Maintain secondary references to contribution IDs with immutable parent and local overlay, not duplicate authority. Index by source implementation/module for removal. Update/retire indexes atomically with canonical contributions; validate frozen admission and deterministic enumeration.
4. Index trait requirements by selector and dispatch side (and trait where useful); begin trait resolution from matching requirement buckets and receiver candidates; preserve inherited/derived rule discovery and all applicable fallback routes.
5. Integrate opt.semantic.open-world-candidate-buckets: publish deterministic bucket fingerprints and observe every relevant bucket including empty/absent, generic/blanket and fallback buckets. Fingerprint complete candidate identities and selection-relevant guard/signature dependencies, not just winner. Retain conservative global fallback for uncertified search families.
6. Only after full differential and edit tests classify a family as certified for persistent proof/body reuse. Record number of bucket reads, candidates enumerated, head matches, proof attempts, removal visits and invalidation fanout.

## Invariants and non-goals

Preserve normative semantic authority, dependency completeness, deterministic canonical outputs, exact resource terminals, shared cancellation, rollback and publication atomicity. Do not conflate focused structural tests with release performance qualification.

No global negative cache, no first-match selection, no duplicate ConformanceIndex authority; do not force nominal indexing for unsupported heads.

## Detailed implementation contract

### Current lookup and mutation architecture

ConformanceIndex stores canonical contributions in ParentMap with optional immutable parent. query_exact filters every lookup-eligible contribution by trait identity and arity before matching target and trait arguments; query_target scans them before collecting referenced impl parameters. remove_source scans to discover impl IDs, then remove scans again. TraitDispatchIndex already has receiver-family/selector/side buckets, but resolve_trait_evidenced_candidates enumerates all trait surfaces, matches requirements and scans the receiver bucket inside each matching trait. This duplicates discovery and is independent of the actual proof solver cost.

The target is not to precompute every possible conformance. It is to bound enumeration to a complete conservative candidate superset and keep the current matcher/proof authority.

### Patch A — exact query index and conservative classifier

```rust
enum HeadClass {
    Nominal(DeclarationId),
    Structural(StructuralFamily),
    Generic,
    Fallback,
}
struct ConformanceSecondaryIndex {
    by_trait: Map<TraitArityKey, Bucket>,
    by_target: Map<HeadClass, Bucket>,
    by_trait_target: Map<(TraitArityKey, HeadClass), Bucket>,
    by_impl: Map<ImplId, Bucket>,
    by_module: Map<ModuleId, Bucket>,
}
```

Use actual canonical IDs and matcher semantics, not spelling, TypeId allocation order or a lossy shape hash. Nominal/applied family indexing is initially easiest; ensure sum-root/case matching, structural types, generic binders, projection and higher-kinded cases remain discoverable via applicable fallback buckets. An unknown query head must visit a conservative larger set. Separate target-only lookup from exact trait lookup. Deduplicate contribution IDs across buckets while preserving reference deterministic order.

Build indexes from canonical contribution storage at creation/admission and update them atomically on insert/retire/replacement. A canonical parent remains read-only; local overlays cannot mutate or shadow frozen contributions outside the current contract. Use source ownership indexes for removal, avoiding full scans on local changes. Measure index build and update cost separately.

### Patch B — trait requirement selector index

Index requirement identity by selector and dispatch side, with per-trait lookup as needed. The owning trait surface remains authoritative for signature, inheritance, visibility and requirement selection. Resolve explicit contributions by joining relevant receiver/selector buckets to matching requirement IDs; enumerate each relevant bucket once. For derived rules, discover all applicable trait/rule combinations from the same indexed requirement set. Preserve multiply inherited requirement expansion and trait-default handling.

```text
requested (receiver, selector, side)
  -> matching requirement IDs
  -> applicable explicit / generic / derived / fallback buckets
  -> canonical head matching and trait-ref specialization
  -> deduplicated goal set
  -> existing proof and normative selection
```

Do not replace generic conformance proof resolution with a selected bucket entry. A bucket enumerates possible contributions; it does not certify applicability.

### Patch C — dependency authority / opt.semantic.open-world-candidate-buckets

| Observation | Why required |
|---|---|
| Exact trait/head bucket, even empty | Matching impl introduction changes answer |
| Generic/blanket and structural buckets | Broad new impl may apply |
| Fallback buckets | Unclassified potential matches |
| Derived rules | Proof may be synthesized without explicit head |
| Trait requirement surface and selector index | Added/removed/inherited requirements change discovery |
| Visibility/import and guards | Candidate membership/applicability may change |
| Selected signature/witness proof products | Result payload authority |

Define deterministic bucket fingerprints from stable identities and selection-relevant product dependencies; avoid whole-program fingerprints for certified exact families. Use existing QueryKind/TraitDispatchBucket products and opt.semantic.open-world-candidate-buckets's owning schema where applicable; extend only through a documented authority decision. Empty bucket identity must be a stable queryable product so addition invalidates prior misses. A fallback global observation is safe but remains a measured conservative limitation; no persistent proof certification until all searched families have complete observations.

### Patch D — differential and mutation fixtures

Compare full candidate sets before proof, exact bindings/trait applications after matching, normative found/ambiguous/terminal outcomes and dependency observations. Retain old enumeration only in tests/reference mode. Test unrelated and matching additions, blanket addition to previously empty query, guard/signature edit, import/visibility change, source removal/readdition, frozen parent plus overlay, structural and unresolved head, derived and inherited candidates, same selector on unrelated traits.

Measure exact and target-only lookups independently at fixed applicable candidate count while unrelated implementation population and trait surface population grow. Record candidate scans, head matches, substitutions, proof attempts, bucket reads, index update time and retained bytes. Include cold initial build and small edit invalidation. Completion of search acceleration is distinct from completion of opt.semantic.open-world-candidate-buckets persistence authority; record each gate separately.

## Verification and acceptance

- [ ] Old/new candidate-set, ordering, ambiguity and coherence parity across exact/generic/conditional/derived/inherited/structural and unresolved forms; explicit matching and unrelated additions/removals.
- [ ] Fixed applicable heads/selector requirements with growing unrelated contributions or traits: unrelated enumeration eliminated in certified lookup; measure index build/update/RSS overhead.
- [ ] Cold/warm dependency parity on empty bucket, matching blanket addition, guard edit, import/visibility change, removal and shadowed candidate emergence.
- [ ] opt.semantic.open-world-candidate-buckets remains canonical persistence authority; do not mark family portable until complete positive/negative observations pass.

Record commit, build profile, fixture identities, reference/optimized outputs, raw structural counters, matched release medians and dispersion, memory/allocations, failures and residual gates. See [verification protocol](../../plans/optimization/semantic/execution/VERIFICATION.md). Close only after the owning program's requirements are reconciled; otherwise retain explicit partial or deferred-with-evidence state.

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
