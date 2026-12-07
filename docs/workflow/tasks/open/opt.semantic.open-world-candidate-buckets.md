# SCN-004 — Partition open-world candidate authority (ARTF003 S8)

Priority: **P0 incremental correctness**  
State: **OPEN — S8 open-world candidate authority remains unimplemented**\
Dependencies: 002  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-012-cross-process-body-proof-persistence](../semantic-compilation-optimization/SCO-012-cross-process-body-proof-persistence.md)
- [OPT-005-compiler-incremental-query-locality](../optimization/OPT-005-compiler-incremental-query-locality.md)

[Program](../../../../plans/semantic-compilation-next-wave/README.md) · [Verification](../../../../plans/semantic-compilation-next-wave/verification/README.md) · [ARTF003 canonical program](../../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

CallableBody and proof/dispatch results cannot persist safely if candidate absence depends on unrecorded open-world search. A single global conformance fingerprint makes every new implementation a global invalidation root.

## Source anchors

`telos-semantic/src/db/key.rs`; `db/query.rs`; `impls.rs`; `traits.rs`; `generic_evidence.rs`; `checker/call.rs`; `incremental/policy.rs`; `canonical_image.rs`; `ARTF003 S8`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory positive, negative and fallback searches: visible names/aliases, inherent/conditional/derived conformances, trait dispatch, generic heads, projections, wildcard or blanket candidates. Define query-owned buckets by stable trait/target head and module/name plus visibility/authority; a concrete lookup must depend on all applicable generic/wildcard/fallback buckets, including empty ones. Publish deterministic candidate-set fingerprints (not selected winner alone); record bucket reads before selection and retire/republish changed buckets when authority changes. Use existing TraitDispatchBucket where sufficient. Keep conservative fallback for searches not yet partitionable. No global negative cache.

## Invariants and acceptance

OW-01–05: unrelated candidate unchanged, matching addition invalidates, negative hit remains green only under complete unchanged authority, removal/blanket/conditional/import changes invalidate, ambiguity and cold parity. Count bucket reads, candidates and fanout.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../../../plans/semantic-compilation-next-wave/STATUS.md). Do not mark measured closure without matched release evidence.

## Candidate completeness contract

Existing `QueryKey::TraitDispatchBucket` is in [db/key.rs](../../../../../telos-semantic/src/db/key.rs). Audit candidate discovery at [impls.rs](../../../../../telos-semantic/src/impls.rs), [traits.rs](../../../../../telos-semantic/src/traits.rs), [generic_evidence.rs](../../../../../telos-semantic/src/generic_evidence.rs) and [checker context](../../../../../telos-semantic/src/checker/context.rs). Proposed bucket names are not assertions that these variants already exist.

For each resolver build a table of lookup input, enumeration universe, candidate filter/order, negative result path, observed keys, producer and mutation sites. For a conformance request on trait T and concrete head H, record all buckets that can contribute: exact (T,H), generic/blanket (T,*), inherited/derived routes if consulted, applicable visibility and dependency authority; for an unresolved head use conservative family completeness. Name lookup must include ordered scope/import shadowing, explicit absent buckets and fallback modules. Fingerprint ordered candidate identity plus selection-relevant product dependencies; generic guard changes may invalidate even when identity list is unchanged. Do not hash only the winning witness. Do not treat an empty bucket as missing query: publish an explicit empty product.

**Example:** checking a previously unimplemented T for H records the empty exact bucket and applicable fallback buckets. Adding T for K must not invalidate the H query unless a shared generic candidate actually changes; adding a matching blanket implementation must invalidate it. Changing constraint on an existing matching candidate must invalidate the proof through its signature/guard product.

Patch order: instrument existing reads → introduce producer and reverse update index → audit empty/fallback paths → add stable keys/fingerprint canonicalization → classify certified families in persistence policy → run matching/unrelated/ambiguity/visibility/deletion tests. Keep uncertified families SessionOnly; a global authority fallback may be correct but is not a locality win. Explicitly test shadowed candidate becoming visible after deletion.
