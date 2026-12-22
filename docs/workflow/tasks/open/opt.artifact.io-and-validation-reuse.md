---
ticket_code: T0050
---

# opt.artifact.io-and-validation-reuse — Eliminate duplicate artifact byte copies, decoding and admission

Priority: P0–P1 | State: OPEN | Evidence: linked focused ticket results; release qualification remains open | Dependencies: opt.artifact.installation-and-runtime-projection runtime projection, opt.compile.package-build-scheduling-and-incrementality receipt/scheduling, opt.runtime.typing-authority authority. Ownership: ARTF001/ARTF002/PERF007.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Historical findings at the 2026-12-02 baseline

- telos-core/src/modules/package_executable.rs::load_package_telosc_from_bytes (~1115): dependencies: &[Vec<u8>] then dependencies.to_vec() deep-clones every dependency blob, bytes.to_vec() clones target. admit_package_set (~593) decodes all blobs and builds admitted composition; after return target StagedTeloscCompilerWire::decode runs again with fresh total budget and TeloscContainerView::parse again solely to identify target/capabilities. Source-confirmed duplicated byte ownership and target decoding; size proportional to artifact set, not guest workload.
- load_package_telosc (~1099) reads all dependencies and target into Vec first; no borrowed/mapped shared input boundary. execute.rs::build_package_artifact_incremental (~165) clones graph.dependency_artifacts, validates cached prior via load_package_telosc_from_bytes (~241), compile closure can load prior again (~171), reassembled result (~189) and freshly built (~210) load again. Some represent intentional independent trust boundaries; count exact calls per disposition before removing. freeze_full_package rebuild sections via payload.to_vec (~378,403).
- incremental/engine.rs reads/hashes object/projection; Archon freeze rereads output. Existing validation and allocation-budget hardening PERF007 must remain. opt.artifact.installation-and-runtime-projection owns retained decoded/runtime representation, this ticket owns byte movement/validation duplication.

## Original solution and remaining acceptance

Change admission input boundary to borrowed immutable slices or Arc<[u8]> shared backing, e.g. admit_package_set(blobs: &[&[u8]], ...) with cheap vector of references; keep lifetimes safe and existing order/target index. If decoded products need ownership beyond call, use shared backing + checked section ranges; never hold pointers into mutable file maps. Path API reads once per artifact, pass references. For target identity/capabilities, return validated target receipt from admit_package_set: exact publishing index/owner, authenticated header capabilities/digest, admitted project ID. Use already decoded target metadata before consuming staged wires; no second decode or unbudgeted parsing. Preserve distinction between header-declared and authenticated capabilities.

Introduce scoped ValidatedArtifactReceipt keyed by actual immutable bytes digest, producer/schema, validation limits/policy, Universe and exact admitted dependency set/authority, with shared decoded/admitted product when needed. A file path, mtime, manifest or caller asserted digest is not authority. Keep receipts in one build/session, not unbounded process-global cache. Reuse only if byte identity and context match; if dependency composition differs, validate against correct prefix. Do not transfer framework authority from cache manifest; preserve compiler-issued receipt. Budget checks apply to cached products according to existing admission contract (do not use cache to bypass a lower limit). Persist only content-addressed data and validated provenance, not trust a deserialized receipt blindly.

Reuse prior validated bytes/product between engine freshness and compile closure via structured receipt rather than separate callbacks that repeat whole admission. For fresh output, retain canonical producer verification and required independent loader validation; optimize common validated intermediate, not skip validation. For reassembly, reuse immutable section slices in builder or stream output with canonical directory offsets/digest and exact atomic write; only if codec supports it. Avoid holding all encoded sections plus final bytes simultaneously where measured. mmap is optional later and must handle file mutation safely; no unsafe mutable external mapping shortcut.

## Acceptance

- Instrument bytes read/copied/hashed, section decode, target decode, validation/admission per digest/context, peak simultaneous raw/decoded buffers and allocation budget. One decode of target per admission; zero deep dependency blob copies at borrowed boundary; exact receipt returned without parse again. Measure large 42MB+ Universe plus package sets and repeated builds, not synthetic empty artifacts only.
- Existing hostile artifact/limit tests, truncated/malformed sections, changed bytes same path, wrong dependency prefix/producer/profile/limits, duplicate owners, stale receipt and untrusted framework receipt. Rejected admission must not spend/publish unrelated authority; preserve deterministic bytes and source-denied execution.
- Cold/unchanged/reassembled/changed-source paths each report justified validation count and phase timing; no trust bypass. Match actual header digest vs raw file digest, preserve atomic projection repair and current generation. Coordinate PERF007 accounting and opt.compile.package-build-scheduling-and-incrementality.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED.**

`load_package_telosc_from_bytes` still accepts `dependencies: &[Vec<u8>]`, performs `dependencies.to_vec()` and `bytes.to_vec()`, then passes the owned blob set to `admit_package_set`. This deep-copies every dependency artifact and the target before admission.

After `admit_package_set` has decoded the blob set, the same target bytes are decoded again with `StagedTeloscCompilerWire::decode` and parsed again with `TeloscContainerView::parse` to recover target project identity and capabilities. The incremental build path also invokes `load_package_telosc_from_bytes` on prior/reassembled/fresh products and performs additional container parses around those calls.

This is source-confirmed byte/decode amplification proportional to artifact-set size. Do not remove validation boundaries blindly: the first implementation should make `admit_package_set` accept borrowed/shared immutable bytes and return the already-authenticated target identity/capability receipt needed by its caller. Count validation/decode invocations by build disposition before attempting broader session reuse.

See `../audits/2026-12-03-architecture-verification/build-and-artifact-pipeline.md`.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.compile.freshness-order-and-projection](../closed/opt.compile.freshness-order-and-projection.md), [opt.artifact.authenticated-admission-reuse](../closed/opt.artifact.authenticated-admission-reuse.md), [opt.artifact.shared-dependency-artifact-bytes](../closed/opt.artifact.shared-dependency-artifact-bytes.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## 2026-12-08 — indexed runtime execution authority

Focused implementation and debug measurement recorded in [the opt log](../../logs/opt/2026-12-08-artifact-index-runtime-execution-authority.md). WCA runtime authority validation 692.202 → 10.750 ms warm (64.4×); broader hostile, package and release qualification remain open. Task remains OPEN / PARTIAL.

## 2026-12-08 — wrapper bootstrap and provenance

See [opt log](../../logs/opt/2026-12-08-check-wrapper-bootstrap-provenance-availability.md). Wrapper validation no longer initializes the full canonical registry for six exact catalog delegates; WCA warm debug 1004.037 -> 4.097 ms. In-place provenance transfer/join reduces WCA phase 889.645 -> 670.584 ms. Focused hostile and differential regressions pass; Ecom full registry initialization and remaining provenance traversal, broad release qualification remain open.

## 2026-12-08 — forwarded authority and capture adjacency

See [opt log](../../logs/opt/2026-12-08-executable-provenance-indexes.md). Ecom unchanged debug provenance 674.376 -> 284.881 ms; forwarded authority 290.903 -> 29.283 ms. Both bounded validation-local indexes preserve exact scan fallback and hostile-input rejection; focused core and registry suite passed with isolated producer-state rerun documented. Remaining leading fixed cost: 9 callable-analysis imports / 980.825 ms. Attribute exact artifact digest, ordered prefix, publisher, limits and relocation lineage before command-local admitted prefix reuse. Existing closed T0104 typed prior receipt is not a general command-level prefix cache. Keep task OPEN / PARTIAL; no release claim.

## 2026-12-08 — plan-local ACQ implementation record reconciliation

- [ACQ-006 — Remove redundant Universe container digest read](../closed/opt.compile.archon.universe-single-authenticated-load.md) · [result](../../logs/opt/2026-12-08-universe-single-authenticated-container-load.md) — STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven.
- [ACQ-008 — Index runtime execution-authority requirements and witnesses](../closed/opt.compile.archon.indexed-runtime-execution-authority.md) · [result](../../logs/opt/2026-12-08-artifact-index-runtime-execution-authority.md) — MEASURED_VERIFIED — focused debug; release qualification open.
- [ACQ-010 — Index eligible runtime wrapper body candidates](../closed/opt.compile.archon.index-wrapper-body-provenance.md) · [result](../../logs/opt/2026-12-08-artifact-index-wrapper-body-provenance.md) — STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven.
- [ACQ-011 — Avoid canonical semantic bootstrap for six exact wrapper delegates](../closed/opt.compile.archon.narrow-wrapper-catalog-authority.md) · [result](../../logs/opt/2026-12-08-runtime-wrapper-narrow-catalog-authority.md) — MEASURED_VERIFIED — focused debug; release qualification open.
- [ACQ-012 — Consume working provenance state and join in place](../closed/opt.compile.archon.in-place-executable-provenance-transfer.md) · [result](../../logs/opt/2026-12-08-executable-provenance-in-place-transfer.md) — MEASURED_VERIFIED — focused debug; release qualification open.
- [ACQ-017 — Project exact canonical runtime intrinsic identities without semantic bootstrap](../closed/opt.compile.archon.verified-runtime-intrinsic-registry-projection.md) · [result](../../logs/opt/2026-12-08-runtime-intrinsic-registry-projection.md) — MEASURED_VERIFIED — focused debug; release qualification open.
- [ACQ-018 — Index exact forwarding caller signature cardinality](../closed/opt.compile.archon.indexed-forwarded-conformance-caller-authority.md) · [result](../../logs/opt/2026-12-08-executable-forwarded-conformance-caller-index.md) — MEASURED_VERIFIED — focused debug; release qualification open.
- [ACQ-019 — Index lexical child prototypes for captured-cell mutation proof](../closed/opt.compile.archon.indexed-nested-prototype-capture-adjacency.md) · [result](../../logs/opt/2026-12-08-executable-nested-prototype-capture-adjacency.md) — MEASURED_VERIFIED — focused debug; release qualification open.

Existing lifecycle and acceptance gates remain unchanged; these are retrospective scoped records, not new global tasks.

## 2026-12-08 — ACQ-020 / ACQ-021

[Admission attribution and transport reuse](../../plans/optimization/compiler/archon/analysis/artifact-admission-import-attribution.md): exact-hit Ecom four admissions, nine callable-analysis imports; no repeated full recorded context. Two portable-prefix candidates remain unproven. Same-transaction borrowed authenticated slices remove eight second container parses in exact hit; four Ecom commands and strict attribution pass, no demonstrated wall-time gain. Seven focused tests passed; feature-off gate remains open; command-scoped prefix reuse remains unimplemented. T0050 remains OPEN / PARTIAL.


## 2026-12-08 — ACQ-022

[Structural result](../../logs/opt/2026-12-08-artifact-elide-duplicate-binding-denotation-import.md): remove repeated binding denotation reconstruction; focused allocation and malformed-binding tests pass. Import-family attribution and isolated release benefit remain open.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Admission accepts borrowed slices, returns target identity/capabilities with the admitted set and can retain dependency projects for prior reuse. The path API still reads file bytes. Do not reimplement the old deep-clone fix. Audit repeated admission at callers and retained projection costs under current policy.

Source anchors: `telos-core/src/modules/package_executable.rs::admit_package_set_with_target, load_package_telosc_from_slices_impl, load_package_telosc_from_bytes`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related planning proposal

[14-validate-semantic-wire-once.md](../../plans/optimization/compiler/incremental/14-validate-semantic-wire-once.md) is the supporting planning record. Current scope and acceptance are recorded below.

## Related planning proposal

[17-read-validated-universe-tables-in-place.md](../../plans/optimization/compiler/incremental/17-read-validated-universe-tables-in-place.md) is the supporting planning record. [Current scope and acceptance](opt.artifact.installation-and-runtime-projection.md) belong to T0041.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 05 · Authenticated transport reuse

T0175 reuses borrowed sections within one admission. Cross-admission reuse requires independent lineage and exact artifact bytes, ordered prefix, publisher, limits and relocation authority. Count remaining metadata/test-entry decoding before extending reuse.

**Acceptance**

Compare first errors, hostile inputs, retries and allocation budgets with independent admission. Reject changed or untrusted authority and preserve transactional publication. Measure net decode/copy savings and release cost before retaining a wider cache.

[Planning record](../../plans/optimization/compiler/incremental/05-decode-each-dependency-once-per-command.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/05-decode-each-dependency-once-per-command.md)

Source entry points to recheck

- [telos-core/src/toolchain/execute.rs](../../../../telos-core/src/toolchain/execute.rs)
- [telos-core/src/modules/package_executable.rs](../../../../telos-core/src/modules/package_executable.rs)
- [telos-core/src/modules/telosc_compiler_wire.rs](../../../../telos-core/src/modules/telosc_compiler_wire.rs)
- [archon/src/build.rs](../../../../archon/src/build.rs)

### 14 · Semantic wire validation reuse

Index the short-lived validation view without granting new authority. Carry only a fully validated immutable wire into a scoped replay path; preserve logical allocation charges and callback order. Start with the zero-scope case and use explicit replay coordinates for expanded cases. Fall back to full validation when equivalence is uncertain.

**Acceptance**

Compare full and indexed paths for forged signatures, missing members, wrong rest/variant shapes, carrier origin, duplicate phases, two ordered defects and tight budgets. Keep indexing if useful independently; defer replay if its cost or trust requirements erase the benefit.

[Planning record](../../plans/optimization/compiler/incremental/14-validate-semantic-wire-once.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/14-validate-semantic-wire-once.md)

Source entry points to recheck

- [telos-compiler-artifact/src/semantic/world.rs](../../../../telos-compiler-artifact/src/semantic/world.rs)
- [telos-core/src/modules/canonical_artifact.rs](../../../../telos-core/src/modules/canonical_artifact.rs)
- [telos-core/src/modules/telosc_compiler_wire.rs](../../../../telos-core/src/modules/telosc_compiler_wire.rs)
- [telos-semantic/src/artifact/import.rs](../../../../telos-semantic/src/artifact/import.rs)

### 21 · Runtime intrinsic receipt qualification

T0171 covers the exact canonical registry projection and its focused evidence. Requalify the independent receipt when source or catalog identity changes; retain full canonical fallback and fail-closed mismatch handling. Wider source-denied and release gates belong to artifact validation.

**Acceptance**

Compare exact catalog, producer and capability identities with the canonical baseline, including stale and hostile receipts. Record release evidence separately. No new registry implementation is required while the recorded scoped contract remains valid.

[Planning record](../../plans/optimization/compiler/incremental/21-requalify-the-intrinsic-registry-receipt.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/21-requalify-the-intrinsic-registry-receipt.md)

Source entry points to recheck

- [telos-semantic/src/runtime_intrinsic.rs](../../../../telos-semantic/src/runtime_intrinsic.rs)
- [telos-core/src/modules/semantic_lowering.rs](../../../../telos-core/src/modules/semantic_lowering.rs)
- [telos-core/src/artifact/validate.rs](../../../../telos-core/src/artifact/validate.rs)
- [telos-core/src/modules/package_executable.rs](../../../../telos-core/src/modules/package_executable.rs)
