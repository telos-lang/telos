---
ticket_code: T0094
---

# opt.semantic.callable-body-evidence — Certify cross-process CallableBody dependencies (ARTF003 S9A)

Priority: **P0 incremental**  
State: **OPEN — cross-process CallableBody evidence remains unimplemented**\
Dependencies: 002, 003, 004  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.cross-process-body-proof-persistence](opt.semantic.cross-process-body-proof-persistence.md)
- [opt.semantic.package-owned-incremental-reconstruction](../closed/opt.semantic.package-owned-incremental-reconstruction.md)

[Program](../../../plans/semantic-compilation-next-wave/README.md) · [Verification](../../../plans/semantic-compilation-next-wave/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

SessionOnly open-world families cannot be assumed green across process boundaries. Persisting fingerprints without reusable body values alone does not eliminate the body provider when its value is required. Package-owned resumption is already structurally wired; do not rebuild it.

## Source anchors

`telos-semantic/src/incremental/{policy,green}.rs`; `canonical_image.rs`; `db/fingerprint.rs`; `session.rs callable replay/convergence`; `checker dependency recording`; `telos-core/src/modules/package_image.rs`; `ARTF003 S9`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Certify exact dependencies for callable source, definition/signature, owner generic contract, field/lifecycle products, candidate buckets, resolved names, call/conformance/projection/static/module-value reads and authority. Audit all initial/provisional/final body phases and parked convergence reads; keep distinct authority and stable fingerprints, without process-local TypeStore IDs. Extend evidence-only persistence only for certified families and complete reachable edges; preserve strict canonical artifact policy. Missing/unrelocatable values still require a provider; instrument green-with-value vs green-without-value. Test dependency closure under additions/removals and cancellation.

## Invariants and acceptance

Persist evidence deterministically and reject incomplete/malformed edges; cold/warm product and diagnostics parity. A proof-only change with unchanged result stops propagation. Report evidence hit separately from avoided provider; do not claim 90% green provider avoidance until 006 provides required values.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../../plans/semantic-compilation-next-wave/STATUS.md). Do not mark measured closure without matched release evidence.

## Evidence certification and trust

[green.rs](../../../../telos-semantic/src/incremental/green.rs) explicitly distinguishes `CachedValueAvailability::EvidenceOnly` and `Cached`; `record_executed` currently writes value: None. [policy.rs](../../../../telos-semantic/src/incremental/policy.rs) maps OpenWorld/Unsupported to SessionOnly. Do not globally flip this mapping. Introduce narrowly certified family/route eligibility, keeping canonical snapshot eligibility distinct from compiler-private persistence.

Create a dependency census per body path: direct syntax, checked signature/definition, generic constraints/owner, name lookup, overload set, witness selection and rejection, field/lifecycle, attribute/proxy authority, static value/initializer, module dependency, inferred result and recursive SCC. For each record exact query key, read site, observed product, negative/fallback case and mutation test. Cover provisional iterations: only publish settled final dependency evidence after convergence; if provisional dependencies influence final result they must be represented by the final proof contract. Retire edges that are no longer read; never keep partial results on terminal failure.

Persisted graph is an advisory cache, not independent semantic authority. Schema validation and content digests alone do not certify that an arbitrary persisted graph lists every dependency. Bind evidence to the admitted prior semantic products, producer, project and dependency world; document trusted local-cache assumptions or independently revalidate proof/dependency completeness. If evidence is corrupt, inconsistent or untrusted under the applicable threat model, reject it and recompute. Do not permit cache rows to mint a witness or executable authority. Coordinate opt.artifact.authenticated-admission-reuse trust policy without conflating semantic cache and executable admission.

Add a regression where a previously absent candidate becomes available, a stale graph omits that bucket edge, and warm result must match clean under the stated threat model. Fuzz malformed keys, duplicate/unsorted edges, unknown versions and budget limits. Keep graph/value evidence isolated in transactional generation; cancellation must not publish a partial graph.
