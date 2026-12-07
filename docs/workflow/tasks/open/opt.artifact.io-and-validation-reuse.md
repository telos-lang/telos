---
ticket_code: T0050
---

# opt.artifact.io-and-validation-reuse — Eliminate duplicate artifact byte copies, decoding and admission

Priority: P0–P1 | State: OPEN / PARTIAL — [opt.artifact.borrowed-artifact-admission-receipt](../closed/opt.artifact.borrowed-artifact-admission-receipt.md) and opt.compile.freshness-order-and-projection–016 close specific reuse/copy slices; broader artifact I/O and admission work remains | Evidence: linked focused ticket results; release qualification remains open | Dependencies: opt.artifact.installation-and-runtime-projection runtime projection, opt.compile.package-build-scheduling-and-incrementality receipt/scheduling, opt.runtime.typing-authority authority. Ownership: ARTF001/ARTF002/PERF007.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- telos-core/src/modules/package_executable.rs::load_package_telosc_from_bytes (~1115): dependencies: &[Vec<u8>] then dependencies.to_vec() deep-clones every dependency blob, bytes.to_vec() clones target. admit_package_set (~593) decodes all blobs and builds admitted composition; after return target StagedTeloscCompilerWire::decode runs again with fresh total budget and TeloscContainerView::parse again solely to identify target/capabilities. Source-confirmed duplicated byte ownership and target decoding; size proportional to artifact set, not guest workload.
- load_package_telosc (~1099) reads all dependencies and target into Vec first; no borrowed/mapped shared input boundary. execute.rs::build_package_artifact_incremental (~165) clones graph.dependency_artifacts, validates cached prior via load_package_telosc_from_bytes (~241), compile closure can load prior again (~171), reassembled result (~189) and freshly built (~210) load again. Some represent intentional independent trust boundaries; count exact calls per disposition before removing. freeze_full_package rebuild sections via payload.to_vec (~378,403).
- incremental/engine.rs reads/hashes object/projection; Archon freeze rereads output. Existing validation and allocation-budget hardening PERF007 must remain. opt.artifact.installation-and-runtime-projection owns retained decoded/runtime representation, this ticket owns byte movement/validation duplication.

## Solution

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

The [next-wave program](../../../plans/semantic-compilation-next-wave/README.md) owns the concrete residual execution slices: [opt.compile.freshness-order-and-projection](../closed/opt.compile.freshness-order-and-projection.md), [opt.artifact.authenticated-admission-reuse](../closed/opt.artifact.authenticated-admission-reuse.md), [opt.artifact.shared-dependency-artifact-bytes](../closed/opt.artifact.shared-dependency-artifact-bytes.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.
