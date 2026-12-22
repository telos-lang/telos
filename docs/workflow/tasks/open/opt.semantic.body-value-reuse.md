---
ticket_code: T0095
---

# opt.semantic.body-value-reuse — Enable measured body value reuse and package resumption locality (S9B/S12)

Priority: **P0 incremental; gated**  
State: **OPEN**
Dependencies: 005  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.semantic.cross-process-body-proof-persistence](opt.semantic.cross-process-body-proof-persistence.md)
- [opt.semantic.incremental-lowering-query-graph](../closed/opt.semantic.incremental-lowering-query-graph.md)
- [opt.semantic.package-owned-incremental-reconstruction](../closed/opt.semantic.package-owned-incremental-reconstruction.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Evidence graphs are advisory and a green body with no value is not a usable checked analysis. Existing resumed package paths require matching exact dependencies; implementation-only dependency changes can still force cold fallback.

## Source anchors

`telos-core/src/modules/{package_image,package_executable,compile,semantic_lowering}.rs`; `telos-semantic/src/session.rs`; `incremental/green.rs`; `canonical_image.rs`; `telos-core/src/toolchain/execute.rs`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Measure reconstruction/relocation/decode versus provider cost. Reuse admitted body values where already available under exact certified authority; otherwise design compiler-private versioned value store with stable IDs, complete relocation for type/value/evidence/local IDs and source attachments, validation budgets, content-addressing and fallback. Never import unchecked cache rows as canonical authority; protect artifact byte parity and producer invalidation. Enable only certified body families behind parity gates. Separately investigate dependency implementation-only changes: exact executable authority still must change even if interface fingerprint stable; reuse semantic products only if precise observed proof inputs match. Preserve module lowering locality and record actual rebuilt modules.

## Invariants and acceptance

Independent new process one-body edit: unrelated providers zero for eligible bodies, at least 90% representative prior nodes green without provider and warm semantic provider time <=25% of cold as provisional ARTF003 gates, with actual values available. Edit/revert, dependency body/signature, source-denied, missing/corrupt cache and producer change yield clean parity.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Value acquisition and compatibility pipeline

Separate two decisions: (A) a product fingerprint is current; (B) the required value can be read under current identity authority. Implement a typed acquisition result such as Served / EvidenceOnly / Rejected, not an untyped digest success. First inventory the canonical prior image's available checked rows and runtime module shards, their existing remapping and producer compatibility. S12 recommends measuring small structural values (shell/signature/field/definition) first; do not jump directly to a new CallableBody wire format. Include per-family decode, relocation, validation, memory and provider timing; cache only when net cost beneficial.

For each value map declaration/callable/module identity, TypeId/row/pack/evidence/static IDs, local binding/expression IDs, source ranges and referenced checked side tables. Build a complete per-family relocation inventory and validate cross-references before installation; do not independently restore half of a callable analysis. Remap diagnostics and source attachments or recheck where relocation unsupported. Keep arena/world authority distinct from package interface digest; do not reuse a value merely because type IDs numerically match. Prefer immutable admitted image shards where available. For a new private cache format use versioned typed sections, bounded decoding, digest and producer checks, missing/corrupt fallback; no unchecked user-controlled proof values.

Dependency change: current execute.rs compares old/new dependency triples only after attempting load. opt.compile.freshness-order-and-projection should reject known unusable prior early; opt.semantic.body-value-reuse may subsequently authorize interface-equivalent semantic reuse only after proving exact observed products and relocating against the new admitted closure. Always rebuild affected executable dependency authority and publication headers. Do not assume interface equality authenticates all private static, reflection or capability dependencies.

Acceptance denominator: distinct eligible prior queries present in current workload, with eligibility exclusions listed before testing; report all prior nodes too to prevent cherry-picking. Evidence-only green and actual value served separately; gate opt.compile.final-qualification against canonical S9 targets. If value persistence is not profitable or sound, record blocked S9 performance gate rather than declaring success.


## 2026-12-08 — typed prior acquisition and dependency classification

[ACQ-023/024 analysis](../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md): typed exact/changed-source acquisition and CheckOnly seed experiment implemented. Ecom edited root reduces body recomputes 362 -> 329 but total debug wall regresses 13.13%; changed-source route remains opt-in, not default. Dependency module-world equality is not semantic authority; exact reuse gate preserved. Existing S8/S9/S12 completion/qualification criteria remain open.


[ACQ-032](../../plans/optimization/compiler/archon/analysis/contextual-rejected-witness-plan-authority.md): proof authority completeness advances independently of value acquisition. Next prioritize a narrow certified pre-provider body family through the default-off ACQ-023 route; measure exclusive acquisition vs provider cost and eligible/all provider avoidance. No T0095 measured gate closed.


[ACQ-033](../../plans/optimization/compiler/archon/analysis/prior-body-value-acquisition-and-exact-prefix-reuse.md): imported analyses are source-free and original observed body evidence is absent. Exact prior prefix optimization removes redundant admission; Ecom edited debug build 6 -> 5 admission sets, 15 -> 12 decodes, 329 bodies unchanged. Restricted body evidence/value acquisition and measured provider avoidance remain open.


[ACQ-034](../../plans/optimization/compiler/archon/analysis/callable-body-acquisition-eligibility-census.md): observed Ecom root edit 298 bodies, no strict literal getter candidates; relaxed no-known-omission/structural-only frontier 2 bodies/0.74 ms, module functions 1653/1943 ms. Diagnostic screen is not certification. Prioritize source-complete module-function checked value/observed edge roundtrip, then measured pre-provider acquisition. No task gate closed.


[ACQ-035 A/B](../../plans/optimization/compiler/archon/analysis/checked-body-send-facts-roundtrip.md): test-only source-only send and bilateral facts canonical relocation roundtrip passed, 3/3 focused unit tests. No full checked value, observed fingerprint frontier, source-movement relocation, provider avoidance or persistence. ACQ-035 partial.


[ACQ-035 C](../../plans/optimization/compiler/archon/analysis/checked-body-ecom-roundtrip-and-authority-blockers.md): real Ecom source-owned diagnostic roundtrip V1 base/sidecar/phase 3/3, original product fingerprint 1/3 due suspected dense binding-ID relocation mismatch. Native edge sets same, six changed DataDeclaration fingerprints. No cache admission. T0094/T0095 remain open.


[ACQ-036 A](../../plans/optimization/compiler/archon/analysis/source-native-binding-relocation.md): source-native binding relocation resolves observed Ecom body FP mismatch (3/3 cold and edited, V2/base/supplement parity). Explicit diagnostic map, ordinary dense unchanged. T0094/T0095 remain open: authenticated completeness, complete source fields, portable exact frontier, provider avoidance and costs.


[ACQ-036 B](../../plans/optimization/compiler/archon/analysis/checked-body-source-attachment-receipt.md): exact-module in-memory trusted receipt and independent formal attachment reconstruction 6/6 on selected Ecom bodies. Durable producer and source relocation authority, complete source facts and portable observed edges outstanding. No admission or provider avoidance.


[ACQ-037 A](../../plans/optimization/compiler/archon/analysis/portable-data-declaration-fingerprints.md): portable DataDeclaration fingerprints repair reproduced raw-slot false-red/false-green; real Ecom selected observed edges stable 219/219 across edit, six prior changed observations eliminated. Exact portable edge codec, full source facts and durable value authority open. No provider avoidance.


## 2026-12-08 — ACQ-037 B/C acquisition prerequisites

The selected three Ecom bodies now have an exact typed portable frontier (15/15 families, 219/219 observations) and mutation-free receiving-generation currentness validation; EnumDeclaration fingerprint portability/completeness is also repaired. This removes major representation/currentness blockers but does not serve a checked body. Provider invocations are not avoided, persistent value storage is absent, and acquisition economics remain unmeasured. T0095 stays OPEN; next value-side gates are remaining source-only facts/compact authority followed by ACQ-038 in-memory pre-provider installation.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. ACQ-038/039 establish detached candidate validation and provider-boundary avoidance in focused tests. Real Ecom shadow installation uses producer dependency authority; independently reconstructed receiving authority and acquisition economics remain open.

Source anchors: `telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate, try_acquire_detached_callable_body`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related planning proposal

[18-reuse-the-admitted-closure-before-freeze.md](../../plans/optimization/compiler/incremental/18-reuse-the-admitted-closure-before-freeze.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 07 · Schedule bodies by observed producers

Classify repeated attempts by changed inputs, parked reads, missing producers and required convergence. Use existing observed authority to order known acyclic producers and coalesce wakeups while known producers remain dirty. Preserve deterministic publication, error order, cancellation and logical budgets. Unknown edges and cycles retain the existing conservative path.

**Acceptance**

For an acyclic known-edge fixture require one expensive consumer execution after producers settle. Compare products, edges, diagnostics and terminal ordering with the original scheduler. Reprice after native dispatch reuse and report time by attempt cause; do not count semantically required retries as savings.

[Planning record](../../plans/optimization/compiler/incremental/07-schedule-bodies-by-observed-producers.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/07-schedule-bodies-by-observed-producers.md)

Source entry points to recheck

- [telos-semantic/src/session.rs](../../../../telos-semantic/src/session.rs)
- [telos-semantic/src/db/query.rs](../../../../telos-semantic/src/db/query.rs)

### 18 · Retained admitted closure before freeze

Retain an immutable admitted closure only under an exact compatibility key covering source and dependency bytes, producer, policy, limits and Universe. Reestablish equality from one coherent request view, sharing each mutable file read. Return explicit hit/miss dispositions and preserve output repair/publication obligations. Route compatible root edits to T0177/T0095.

**Acceptance**

Compare cold paths for dependency publication races, missing outputs, source-denied imports, cancellation and subsequent full build. Require zero dependency freezes, decodes and executable validations on a compatible body edit; unchanged requests also avoid root updates and providers.

[Planning record](../../plans/optimization/compiler/incremental/18-reuse-the-admitted-closure-before-freeze.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/18-reuse-the-admitted-closure-before-freeze.md)

Source entry points to recheck

- [archon/src/build.rs](../../../../archon/src/build.rs)
- [telos-core/src/toolchain/execute.rs](../../../../telos-core/src/toolchain/execute.rs)
- [telos-core/src/modules/package_executable.rs](../../../../telos-core/src/modules/package_executable.rs)
- [telos-core/src/incremental/engine.rs](../../../../telos-core/src/incremental/engine.rs)
- [telos-core/src/incremental/state.rs](../../../../telos-core/src/incremental/state.rs)
- [archon/tests/vertical.rs](../../../../archon/tests/vertical.rs)
- [telos-core/tests/core/modules/plan_parity.rs](../../../../telos-core/tests/core/modules/plan_parity.rs)
