# SCN-004 — Partition open-world candidate authority (ARTF003 S8)

Priority: **P0 incremental correctness**  
State: **PLANNED / not implemented by this program**  
Dependencies: 002  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [SCO-012-cross-process-body-proof-persistence](../../semantic-compilation-optimization/tickets/SCO-012-cross-process-body-proof-persistence.md)
- [OPT-005-compiler-incremental-query-locality](../../optimization/tickets/OPT-005-compiler-incremental-query-locality.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

CallableBody and proof/dispatch results cannot persist safely if candidate absence depends on unrecorded open-world search. A single global conformance fingerprint makes every new implementation a global invalidation root.

## Source anchors

`telos-semantic/src/db/key.rs`; `db/query.rs`; `impls.rs`; `traits.rs`; `generic_evidence.rs`; `checker/call.rs`; `incremental/policy.rs`; `canonical_image.rs`; `ARTF003 S8`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory positive, negative and fallback searches: visible names/aliases, inherent/conditional/derived conformances, trait dispatch, generic heads, projections, wildcard or blanket candidates. Define query-owned buckets by stable trait/target head and module/name plus visibility/authority; a concrete lookup must depend on all applicable generic/wildcard/fallback buckets, including empty ones. Publish deterministic candidate-set fingerprints (not selected winner alone); record bucket reads before selection and retire/republish changed buckets when authority changes. Use existing TraitDispatchBucket where sufficient. Keep conservative fallback for searches not yet partitionable. No global negative cache.

## Invariants and acceptance

OW-01–05: unrelated candidate unchanged, matching addition invalidates, negative hit remains green only under complete unchanged authority, removal/blanket/conditional/import changes invalidate, ambiguity and cold parity. Count bucket reads, candidates and fanout.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
