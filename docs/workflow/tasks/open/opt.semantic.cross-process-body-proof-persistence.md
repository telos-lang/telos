---
ticket_code: T0127
---

# opt.semantic.cross-process-body-proof-persistence — Extend cross-process semantic persistence only with complete open-world authority

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/canonical_image.rs::canonical_query_persistence and incremental/policy.rs keep open-world query kinds session-only.

**Remaining** Inventory every observed dependency and reject nonportable evidence before promotion. Test changed and previously empty candidate sets, producer mismatch and relocation against cold results.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P1/P2**  
Parents: [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md), [opt.semantic.package-owned-incremental-reconstruction](../closed/opt.semantic.package-owned-incremental-reconstruction.md)  
Primary sources: `telos-semantic/src/canonical_image.rs`, `incremental/policy.rs`, persisted query graph/image code

## Current source reconciliation — 2026-12-05

Baseline `ac98856b7b1c165fda97ef09ab5ff5b4956957be`. ARTF003 owns persistence. Evidence-only green without a usable checked value does not avoid a required provider. Certify bucket completeness and relocation before value reuse. Residual execution/qualification: [opt.semantic.open-world-candidate-buckets](opt.semantic.open-world-candidate-buckets.md), [opt.semantic.callable-body-evidence](opt.semantic.callable-body-evidence.md), [opt.semantic.body-value-reuse](opt.semantic.body-value-reuse.md). The original source findings below describe the historical baseline, not a claim that all original defects still exist. No new runtime measurement is asserted.

## Verified current policy

`CanonicalQueryPersistence::OpenWorld` currently includes:

- GenericConformance;
- ConformanceDispatch;
- EffectiveWitnessRoute;
- TraitDispatchBucket;
- CallableBody;
- CheckedStaticBody.

`incremental_query_persistence` maps OpenWorld and Unsupported families to `SessionOnly`.

The policy comment explicitly says open-world bodies/proofs/dispatch stay session-only until sound evidence slices exist.

This is a correctness boundary, not an accidental missing optimization.

## Correct staging

The first draft suggested callable body value persistence as an obvious first stage. Verification shows that assumption is too strong because a callable body may observe session-only/open-world proof/candidate facts.

New sequence:

### Stage A — dependency-authority audit
For each target query kind, enumerate every observed dependency family and classify whether its evidence can survive process restart.

A target cannot move to ValueAndEvidence if one semantically relevant dependency is unverifiable.

### Stage B — persist missing world evidence
Candidate examples:

- candidate catalog fingerprint;
- trait surface;
- relevant hierarchy edge set/fingerprint;
- imported/public name candidate set;
- conformance head/admission set;
- negative-proof world authority;
- static evaluator/definition authority.

The evidence primitive may persist without persisting its typed value.

### Stage C — checked body value
Promote CallableBody only when its full observed dependency closure is revalidatable.

### Stage D — checked static body
Add static evaluation authority/resource semantics.

### Stage E — generic proof/dispatch
Promote negative proofs and selection routes only when candidate-universe closure is explicit.

## Value vs evidence distinction

Use the existing policy:

- `EvidenceOnly`: enough to validate dependents but recompute value;
- `ValueAndEvidence`: typed value itself can be safely reused;
- `SessionOnly`: cannot validate across restart.

Some current Unsupported families may first become EvidenceOnly before any OpenWorld value moves.

## Negative proof rule

A cached “no conformance/candidate applies” result is valid only if the complete relevant candidate universe is unchanged.

Recording only the winner/failed candidate list observed in the previous process is insufficient if a newly added candidate could now apply.

## Type identity / relocation

Persisted typed values may contain TypeIds and semantic IDs. Reuse requires:

- validated frozen/canonical store lineage; or
- explicit stable relocation into current canonical store.

Never deserialize raw workspace-local IDs into a semantically unrelated store.

## Failure mode

Any mismatch or incomplete authority yields:

- explicit reuse rejection reason;
- safe recomputation/cold fallback;
- no partial product publication.

## Tests by promoted family

- restart unchanged -> reuse;
- unrelated edit -> reuse;
- exact dependency edit -> invalidate;
- new conformance candidate -> prior negative proof invalidates;
- removed candidate -> selection invalidates;
- hierarchy change;
- producer/schema change;
- source removal/retirement;
- malformed/corrupt persisted data;
- cold/resumed semantic diagnostics and behavior equal.

## Metrics

- persisted evidence/value entries by kind;
- resume candidates;
- validated reuse;
- dependency mismatch;
- missing evidence authority;
- producer/schema rejection;
- relocation/decode rejection;
- fallback reason;
- disk bytes.

## Closure

No query family changes persistence class without a written dependency-authority proof plus adversarial invalidation tests. Reuse rate is secondary to soundness.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
