---
ticket_code: T0093
---

# opt.semantic.open-world-candidate-buckets — Partition open-world candidate authority (ARTF003 S8)

Priority: **P0 incremental correctness**  
State: **OPEN — S8 candidate authority is partially implemented**\
Dependencies: 002  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.cross-process-body-proof-persistence](opt.semantic.cross-process-body-proof-persistence.md)
- [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

CallableBody and proof/dispatch results cannot persist safely if candidate absence depends on unrecorded open-world search. A single global conformance fingerprint makes every new implementation a global invalidation root.

## Source anchors

`telos-semantic/src/db/key.rs`; `db/query.rs`; `impls.rs`; `traits.rs`; `generic_evidence.rs`; `checker/call.rs`; `incremental/policy.rs`; `canonical_image.rs`; `ARTF003 S8`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory positive, negative and fallback searches: visible names/aliases, inherent/conditional/derived conformances, trait dispatch, generic heads, projections, wildcard or blanket candidates. Extend the existing trait-dispatch buckets only where their authority is incomplete. For remaining name/import searches, define query-owned buckets by stable module/name plus visibility/authority; a concrete lookup must depend on all applicable generic/wildcard/fallback buckets, including empty ones. Publish deterministic candidate-set fingerprints (not selected winner alone); record bucket reads before selection and retire/republish changed buckets when authority changes. Use existing TraitDispatchBucket where sufficient. Keep conservative fallback for searches not yet partitionable. No global negative cache.

## Invariants and acceptance

OW-01–05: unrelated candidate unchanged, matching addition invalidates, negative hit remains green only under complete unchanged authority, removal/blanket/conditional/import changes invalidate, ambiguity and cold parity. Count bucket reads, candidates and fanout.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Candidate completeness contract

Existing `QueryKey::TraitDispatchBucket` is in [db/key.rs](../../../../telos-semantic/src/db/key.rs). Audit candidate discovery at [impls.rs](../../../../telos-semantic/src/impls.rs), [traits.rs](../../../../telos-semantic/src/traits.rs), [generic_evidence.rs](../../../../telos-semantic/src/generic_evidence.rs) and [checker context](../../../../telos-semantic/src/checker/context.rs). The existing trait-dispatch bucket is the starting point. Verify separate authority for the other lookup families before introducing new keys.

For each resolver build a table of lookup input, enumeration universe, candidate filter/order, negative result path, observed keys, producer and mutation sites. For a conformance request on trait T and concrete head H, record all buckets that can contribute: exact (T,H), generic/blanket (T,*), inherited/derived routes if consulted, applicable visibility and dependency authority; for an unresolved head use conservative family completeness. Name lookup must include ordered scope/import shadowing, explicit absent buckets and fallback modules. Fingerprint ordered candidate identity plus selection-relevant product dependencies; generic guard changes may invalidate even when identity list is unchanged. Do not hash only the winning witness. Do not treat an empty bucket as missing query: publish an explicit empty product.

**Example:** checking a previously unimplemented T for H records the empty exact bucket and applicable fallback buckets. Adding T for K must not invalidate the H query unless a shared generic candidate actually changes; adding a matching blanket implementation must invalidate it. Changing constraint on an existing matching candidate must invalidate the proof through its signature/guard product.

Patch order: instrument existing reads → introduce producer and reverse update index → audit empty/fallback paths → add stable keys/fingerprint canonicalization → classify certified families in persistence policy → run matching/unrelated/ambiguity/visibility/deletion tests. Keep uncertified families SessionOnly; a global authority fallback may be correct but is not a locality win. Explicitly test shadowed candidate becoming visible after deletion.


## 2026-12-08 — explicit candidate observation slice

[ACQ-025/026](../../plans/optimization/compiler/archon/analysis/open-world-dispatch-observations-and-exact-match-reuse.md): ordinary fallback now observes existing explicit candidate buckets before selection; six-revision incremental/cold test passes. Share exact match slice within generic proof dependency capture. Guarded rule selector discovery, competing proof prerequisites, associated selector base and trait/target catalog partition remain open. No persistence-policy change.


## 2026-12-08 — guarded selector discovery

[ACQ-027](../../plans/optimization/compiler/archon/analysis/guarded-dispatch-selector-authority.md) adds live selector/side guarded discovery root (including empty); eight-revision regression passes. Separate root preserves explicit bucket contract and wire format. Rejected proof antecedents and other lookup families remain open.


## 2026-12-08 — prepared guarded discovery authority

[ACQ-028](../../plans/optimization/compiler/archon/analysis/prepared-guarded-discovery-authority.md): exact parity with uncached ACQ-027 discovery, prepared once per revision, direct empty lookup. 19/19 incremental integration tests and Ecom smoke pass; no qualified speedup. Rejected candidate prerequisites and other families remain uncertified.


[ACQ-029](../../plans/optimization/compiler/archon/analysis/contextual-dispatch-proof-read-frontier.md): observe contextual attempted propositions and source owner catalogs. Exact/target-wide discovery, witness and contract completeness remain open.


[ACQ-030](../../plans/optimization/compiler/archon/analysis/live-conformance-discovery-partitions.md): actual exact and target-wide discovery roots cover implied-parent emergence from third module. Existing coarse catalogs retained; complete witness/contract and other authority before partition promotion.


[ACQ-031](../../plans/optimization/compiler/archon/analysis/contextual-rejected-supertrait-contract-authority.md): existing rejected child-contract implication reads now recorded through TraitSurface; baseline stale dispatch reproduced, candidate cold parity and 23/23 integration. Finite read-family backlog recorded; rejected witness/absence, nested resolver, projections and portable certification remain open.


[ACQ-032](../../plans/optimization/compiler/archon/analysis/contextual-rejected-witness-plan-authority.md): existing exact witness plan observed even when rejected by completeness/constraints; baseline cold parity passes, candidate exact dependency and 24/24 incremental. Missing/provisional/retired plans and other read families still unverified. No persistence promotion or coarse authority removal.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/trait_dispatch.rs::TraitDispatchBucketKey and bucket_fingerprint implement partitioned candidate authority; db/key.rs::TraitDispatchBucket and db/query.rs record bucket dependencies. Guarded selector observation is documented in the existing ticket.

Candidate buckets are partially implemented. Audit unresolved and fallback heads, negative name/import lookups and guard changes before claiming open-world completeness. No tests or builds were run for this review.
