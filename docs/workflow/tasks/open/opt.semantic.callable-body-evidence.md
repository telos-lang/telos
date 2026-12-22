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

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

SessionOnly open-world families cannot be assumed green across process boundaries. Persisting fingerprints without reusable body values alone does not eliminate the body provider when its value is required. Package-owned resumption is already structurally wired; do not rebuild it.

## Source anchors

`telos-semantic/src/incremental/{policy,green}.rs`; `canonical_image.rs`; `db/fingerprint.rs`; `session.rs callable replay/convergence`; `checker dependency recording`; `telos-core/src/modules/package_image.rs`; `ARTF003 S9`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Certify exact dependencies for callable source, definition/signature, owner generic contract, field/lifecycle products, candidate buckets, resolved names, call/conformance/projection/static/module-value reads and authority. Audit all initial/provisional/final body phases and parked convergence reads; keep distinct authority and stable fingerprints, without process-local TypeStore IDs. Extend evidence-only persistence only for certified families and complete reachable edges; preserve strict canonical artifact policy. Missing/unrelocatable values still require a provider; instrument green-with-value vs green-without-value. Test dependency closure under additions/removals and cancellation.

## Invariants and acceptance

Persist evidence deterministically and reject incomplete/malformed edges; cold/warm product and diagnostics parity. A proof-only change with unchanged result stops propagation. Report evidence hit separately from avoided provider; do not claim 90% green provider avoidance until 006 provides required values.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Evidence certification and trust

[green.rs](../../../../telos-semantic/src/incremental/green.rs) explicitly distinguishes `CachedValueAvailability::EvidenceOnly` and `Cached`; `record_executed` currently writes value: None. [policy.rs](../../../../telos-semantic/src/incremental/policy.rs) maps OpenWorld/Unsupported to SessionOnly. Do not globally flip this mapping. Introduce narrowly certified family/route eligibility, keeping canonical snapshot eligibility distinct from compiler-private persistence.

Create a dependency census per body path: direct syntax, checked signature/definition, generic constraints/owner, name lookup, overload set, witness selection and rejection, field/lifecycle, attribute/proxy authority, static value/initializer, module dependency, inferred result and recursive SCC. For each record exact query key, read site, observed product, negative/fallback case and mutation test. Cover provisional iterations: only publish settled final dependency evidence after convergence; if provisional dependencies influence final result they must be represented by the final proof contract. Retire edges that are no longer read; never keep partial results on terminal failure.

Persisted graph is an advisory cache, not independent semantic authority. Schema validation and content digests alone do not certify that an arbitrary persisted graph lists every dependency. Bind evidence to the admitted prior semantic products, producer, project and dependency world; document trusted local-cache assumptions or independently revalidate proof/dependency completeness. If evidence is corrupt, inconsistent or untrusted under the applicable threat model, reject it and recompute. Do not permit cache rows to mint a witness or executable authority. Coordinate opt.artifact.authenticated-admission-reuse trust policy without conflating semantic cache and executable admission.

Add a regression where a previously absent candidate becomes available, a stale graph omits that bucket edge, and warm result must match clean under the stated threat model. Fuzz malformed keys, duplicate/unsorted edges, unknown versions and budget limits. Keep graph/value evidence isolated in transactional generation; cancellation must not publish a partial graph.


## 2026-12-08 — explicit candidate discovery edge

[ACQ-025/026](../../plans/optimization/compiler/archon/analysis/open-world-dispatch-observations-and-exact-match-reuse.md) adds ordinary explicit bucket observations and removes duplicate exact matching during generic-conformance dependency recording. This is only one dependency family; no cross-process CallableBody evidence certification or policy promotion.


## 2026-12-08 — guarded selector body observation

[ACQ-027](../../plans/optimization/compiler/archon/analysis/guarded-dispatch-selector-authority.md) records guarded discovery read in live body graph, validates publication, replay and tentative read. No portable dependency row, no persistence-policy promotion. Complete rejected candidate prerequisite/lexical evidence contract before cross-process body certification.


## 2026-12-08 — guarded observation fixed-cost reduction

[ACQ-028](../../plans/optimization/compiler/archon/analysis/prepared-guarded-discovery-authority.md) preserves live observations with bounded prepared authority; no portable or cross-process promotion. Next capture rejected proof dependencies under contextual/global authority distinction.


[ACQ-029](../../plans/optimization/compiler/archon/analysis/contextual-dispatch-proof-read-frontier.md): scoped rejected-candidate catalog observations, no portable promotion.


[ACQ-030](../../plans/optimization/compiler/archon/analysis/live-conformance-discovery-partitions.md): live contextual discovery observations now include actual index partitions, including negatives. 22/22 integration; no portable promotion. T0094 remains partial.


[ACQ-031](../../plans/optimization/compiler/archon/analysis/contextual-rejected-supertrait-contract-authority.md): existing rejected child-contract implication reads now recorded through TraitSurface; baseline stale dispatch reproduced, candidate cold parity and 23/23 integration. Finite read-family backlog recorded; rejected witness/absence, nested resolver, projections and portable certification remain open.


[ACQ-032](../../plans/optimization/compiler/archon/analysis/contextual-rejected-witness-plan-authority.md): existing exact witness plan observed even when rejected by completeness/constraints; baseline cold parity passes, candidate exact dependency and 24/24 incremental. Missing/provisional/retired plans and other read families still unverified. No persistence promotion or coarse authority removal.


[ACQ-034](../../plans/optimization/compiler/archon/analysis/callable-body-acquisition-eligibility-census.md): observed Ecom root edit 298 bodies, no strict literal getter candidates; relaxed no-known-omission/structural-only frontier 2 bodies/0.74 ms, module functions 1653/1943 ms. Diagnostic screen is not certification. Prioritize source-complete module-function checked value/observed edge roundtrip, then measured pre-provider acquisition. No task gate closed.


[ACQ-035 A/B](../../plans/optimization/compiler/archon/analysis/checked-body-send-facts-roundtrip.md): test-only source-only send and bilateral facts canonical relocation roundtrip passed, 3/3 focused unit tests. No full checked value, observed fingerprint frontier, source-movement relocation, provider avoidance or persistence. ACQ-035 partial.


[ACQ-035 C](../../plans/optimization/compiler/archon/analysis/checked-body-ecom-roundtrip-and-authority-blockers.md): real Ecom source-owned diagnostic roundtrip V1 base/sidecar/phase 3/3, original product fingerprint 1/3 due suspected dense binding-ID relocation mismatch. Native edge sets same, six changed DataDeclaration fingerprints. No cache admission. T0094/T0095 remain open.


[ACQ-036 A](../../plans/optimization/compiler/archon/analysis/source-native-binding-relocation.md): source-native binding relocation resolves observed Ecom body FP mismatch (3/3 cold and edited, V2/base/supplement parity). Explicit diagnostic map, ordinary dense unchanged. T0094/T0095 remain open: authenticated completeness, complete source fields, portable exact frontier, provider avoidance and costs.


[ACQ-036 B](../../plans/optimization/compiler/archon/analysis/checked-body-source-attachment-receipt.md): exact-module in-memory trusted receipt and independent formal attachment reconstruction 6/6 on selected Ecom bodies. Durable producer and source relocation authority, complete source facts and portable observed edges outstanding. No admission or provider avoidance.


[ACQ-037 A](../../plans/optimization/compiler/archon/analysis/portable-data-declaration-fingerprints.md): portable DataDeclaration fingerprints repair reproduced raw-slot false-red/false-green; real Ecom selected observed edges stable 219/219 across edit, six prior changed observations eliminated. Exact portable edge codec, full source facts and durable value authority open. No provider avoidance.


## 2026-12-08 — ACQ-037 B/C portable frontier/currentness and enum authority

[ACQ-037 B](../../plans/optimization/compiler/archon/analysis/portable-observed-callable-dependency-frontier.md) now transports the exact selected CallableBody observation frontier through typed stable keys: 15/15 families, 219/219 Ecom observations, no lost/added/changed rows, fail-closed duplicate/conflict/incomplete/unsupported handling. Receiving currentness reuses SemanticDb live-publication validation and distinguishes current empty authority from missing/noncurrent authority. [ACQ-037 C](../../plans/optimization/compiler/archon/analysis/portable-enum-declaration-fingerprints.md) repairs EnumDeclaration arena-local fingerprints and audited completeness omissions. No cross-process cache or body installation yet; T0094 remains open.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::DetachedCallableBodyCandidate and try_acquire_callable_body_candidate capture and validate typed observations; ACQ-039 records provider-boundary fallback. trait_dispatch.rs supplies bucket fingerprints.

Cross-process evidence remains separate from process-local acquisition. Complete receiving authority and portability before claiming persistent CallableBody reuse. No tests or builds were run for this review.
