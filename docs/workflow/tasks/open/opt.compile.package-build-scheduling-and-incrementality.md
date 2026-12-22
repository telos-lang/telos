---
ticket_code: T0049
---

# opt.compile.package-build-scheduling-and-incrementality — Complete real package-level incremental builds and bounded parallel scheduling

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/modules/package_image.rs::PackageSemanticSessionSeed and telos-semantic/src/session.rs support retained package state; db/query.rs has opt-in checked-body acquisition.

**Remaining** Compare cold and incremental package DAG results and artifact bytes after dependency changes and reversion. Measure ready-queue scheduling, worker memory and independent dependency validation.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P0 for developer build latency | Evidence: child-ticket evidence; residual scope under opt.compile.package-dag-locality | Dependencies: opt.compile.incremental-query-locality, opt.artifact.io-and-validation-reuse, opt.runtime.observability-and-performance-qualification. Ownership: ARTF002, BUILDWORK-P0, Archon workspace.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- archon/src/scheduler.rs::WorkspaceBuildExecutor::compile_libraries (~108) documents bounded parallel execution and holds jobs, but loops sequentially, uses Arc<Mutex<BTreeMap>> without workers, constructs Builder each node and injects all prior built packages. archon/src/build.rs::build_libraries (~430) likewise serial topo traversal. Independent package siblings cannot overlap in these paths. Do not assume all commands use this scheduler; inspect entry routes.
- telos-core/src/toolchain/execute.rs::build_package_artifact_incremental (~76) calls realize_graph before freshness decision; compile closure (~171–210) handles Reassembled prior artifact by copying sections/rebuilding, otherwise rejects valid prior with literal "package-owned mutable query reconstruction is not yet available" then calls full package compiler. Thus package incremental state exists but actual changed-source semantic reconstruction is incomplete. Unchanged and reassembly cases are not retained semantic incremental compilation.
- incremental/engine.rs::build_inner (~325) reads/hashes/validates prior artifact before computing source build key. Unchanged branch (~393) reads/hashes projected output and rereads already-held object bytes on repair. scan_and_hash_sources (~640) already has stat index; do not replace it with unsafe mtime-only cache. opt.artifact.io-and-validation-reuse owns duplicated admission/bytes.
- build.rs::freeze (~400) discards BuildReport and rereads output to get digest. Verify digest domain (object content digest vs container header digest) before extending receipt; do not substitute non-equivalent digest.

## Solution

Build a dependency-aware scheduler over existing ResolvedPackageGraph. Compute ready nodes by required normal/dev edge closure and predecessor completion count; fixed worker pool bounded by --jobs AND measured memory budget. Share immutable toolchain/graph/receipts, use one build task per exact node/profile/config/authority key, inject only required dependency closure, not every previously built package. Keep state locks owned by compiler (avoid self-deadlock). Do not concurrently compile same state/projection key; distinct target/state directories for incompatible configs. On failure, block dependent nodes, preserve existing keep-going/error semantics and deterministic reporting, cancel/finish safe in-flight tasks, no partial publication. Avoid multi-process oversubscription with Rust or semantic internal workers. On single dependency chain, parallelism cannot help; measure critical path.

For changed-source package reuse, integrate existing ARTF002 GenerationManifest/query graph and producer fingerprints with a retained semantic session over immutable admitted external prefix. Reconstruct/rebind package-owned query products only after validated dependency/source/producer authority and exact store lineage; compare changed module fingerprints, invalidate true dependants via opt.compile.incremental-query-locality, regenerate affected executable modules and reassemble deterministic artifact. Reuse unchanged linked/semantic/executable modules only with complete dependencies and exact canonical relocation; producer/schema/feature/dependency/interface changes must invalidate appropriate stages. Maintain private mutable workspace over immutable artifact, not mutate external generations. If any prerequisite missing, explicit safe cold fallback with reason. Do not claim warm path by header-only reassembly after semantic edits.

Move cheap build-key/source input comparison before avoidable expensive prior admission for paths that cannot reuse it; preserve strict cached artifact authentication and framework compiler receipts. If valid unchanged cache is selected, validate once and pass scoped receipt to later consumers (opt.artifact.io-and-validation-reuse). Repair projection from already validated bytes, not reread; return authoritative header digest via build report/receipt to Archon. Keep atomic generation commit/current pointer and content-addressed artifact integrity, offline and force-cold behavior.

## Acceptance

- Synthetic diamond DAG: jobs=1 vs jobs=2/4, independent nodes overlap under bounded cap; shared dependency compiled exactly once, deterministic receipts, failure blocks dependants and no corrupt state. Concurrent target/profile builds and lock/cancel tests. Measure aggregate peak RSS and critical path, not only wall time.
- Retained package private-body edit reuses unchanged module/query products, public/interface/constraint/import changes rebuild exact closure. Compare full cold vs incremental semantics/artifact and tests. Explicit rejection reasons and no fake Unchanged from stale stat metadata (test same-size edits, replaced path, failed builds, restored timestamp policy). Verify source deletion and dependency changes.
- Actual Archon check/build/test warm path counters: graph realizations, bytes read, validation count, compile disposition, modules rebuilt/reused; no redundant prior admission on nonreusable key, no extra projection read on repair. Parser/HTTP/Ecom release latency measured using opt.runtime.observability-and-performance-qualification.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED.**

The current `WorkspaceBuildExecutor::compile_libraries` still iterates `library_nodes` serially. It allocates shared `Arc<Mutex<BTreeMap<...>>>` state and honors a `jobs` field at construction, but this function creates no worker tasks or threads; each `Builder::build_single_library` completes before the next node begins. The older `Builder::build_libraries` path also walks the resolved topological order serially. Independent siblings therefore cannot overlap in either inspected path.

Changed-source package reuse is also still incomplete. `build_package_artifact_incremental` admits a prior package, handles the narrow reassembled case, and otherwise rejects an executable prior artifact with the literal reason `package-owned mutable query reconstruction is not yet available` before performing a full package build. This confirms that current warm/reassembly support is not semantic incremental compilation of edited package-owned source.

Keep scheduling and semantic reuse as separate implementation slices. Parallel scheduling can use existing cold/warm build operations without waiting for query-local invalidation, while changed-source reuse must remain subordinate to ARTF002/opt.compile.incremental-query-locality authority and invalidation rules. Measure peak RSS as well as critical-path latency before selecting a default worker cap.

See `../audits/2026-12-03-architecture-verification/build-and-artifact-pipeline.md`.

## 2026-12-05 — residual execution linkage

The [next-wave program](../../plans/optimization/compiler/coordination/README.md) owns the concrete residual execution slices: [opt.semantic.body-value-reuse](opt.semantic.body-value-reuse.md), [opt.compile.freshness-order-and-projection](../closed/opt.compile.freshness-order-and-projection.md), [opt.compile.package-dag-locality](opt.compile.package-dag-locality.md). Reuse the existing contract and implemented foundations of this ticket; do not repeat already-landed work. Structural findings are not release qualification. Current status and ownership are recorded in the new program; historical evidence here remains scoped to its original revision.

## Follow-up implementation detail (2026-12-05)

S13 decision follows semantic locality; exact lowering counts, not loaded module count. See [opt.artifact.executable-cache-decision](opt.artifact.executable-cache-decision.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.

## 2026-12-08 — deterministic artifact reversion slice

Measure cold vs incremental edit/revert divergence localized to semantic dependency observation order and metadata root ordinal assignment by native TypeId. Scoped canonical export ordering implemented; strict five-stage Measure candidate debug parity passed. Existing task remains open for wider regression and release verification. See [analysis](../../plans/optimization/compiler/archon/analysis/measure-artifact-reversion-parity.md) and [opt log](../../logs/opt/2026-12-08-incremental-artifact-reversion-parity.md).

## 2026-12-08 — exact historical generation restoration

Typed validated engine direct BuildKey history lookup and atomic Restored disposition implemented. Ecom dependency reversion avoids all semantic updates; separate evicted-history Measure fixture preserves real reconstruction byte parity. 15 isolated engine tests and 14 package commands passed. No additional ticket. Broader/release gates remain open. [Analysis](../../plans/optimization/compiler/archon/analysis/historical-generation-reuse.md).

## 2026-12-08 — plan-local ACQ implementation record reconciliation

- [ACQ-015 — Restore history-independent portable artifact identity](../closed/opt.compile.archon.deterministic-artifact-reversion-parity.md) · [result](../../logs/opt/2026-12-08-incremental-artifact-reversion-parity.md) — STRUCTURAL_VERIFIED — exact byte parity and downstream work elimination; release timing open.
- [ACQ-016 — Restore exact retained generation instead of recompiling after reversion](../closed/opt.compile.archon.exact-historical-generation-restoration.md) · [result](../../logs/opt/2026-12-08-historical-generation-restoration.md) — MEASURED_VERIFIED — focused debug; release qualification open.

Existing lifecycle and acceptance gates remain unchanged; these are retrospective scoped records, not new global tasks.


## 2026-12-08 — typed prior acquisition and dependency classification

[ACQ-023/024 analysis](../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md): typed exact/changed-source acquisition and CheckOnly seed experiment implemented. Ecom edited root reduces body recomputes 362 -> 329 but total debug wall regresses 13.13%; changed-source route remains opt-in, not default. Dependency module-world equality is not semantic authority; exact reuse gate preserved. Existing S8/S9/S12 completion/qualification criteria remain open.

## Related planning proposal

[13-project-and-assemble-packages-once.md](../../plans/optimization/compiler/incremental/13-project-and-assemble-packages-once.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 04 · Check-only dependency products

T0156 removes discarded compiler-image work from check-only capture. Determine actual downstream demand before omitting executable freezes; retain package output, receipt and framework obligations where required. Preserve the full path for build, run and test.

**Acceptance**

Compare check-only and full paths for diagnostics, dependency order, artifacts and required receipts. Count avoided freezes and actual consumers, and measure the surviving workload. Do not eliminate a freeze needed by a later consumer.

[Planning record](../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/04-check-dependencies-without-executable-freeze.md)

Source entry points to recheck

- [archon/src/build.rs](../../../../archon/src/build.rs)
- [telos-core/src/toolchain/execute.rs](../../../../telos-core/src/toolchain/execute.rs)
- [telos-core/src/modules/package_artifact.rs](../../../../telos-core/src/modules/package_artifact.rs)
- [telos-core/src/modules/package_executable.rs](../../../../telos-core/src/modules/package_executable.rs)
- [archon/tests/vertical.rs](../../../../archon/tests/vertical.rs)
- [telos-core/tests/core/modules/plan_parity.rs](../../../../telos-core/tests/core/modules/plan_parity.rs)

### 13 · Package projection and assembly

Attribute one package node through request, projection, writer and visible result. Return one sealed compiler projection with each compiler-domain digest computed once. Reuse its section buffers for assembly only where byte parity holds; retain the authoritative final container admission. Preflight external owners only if repeated projection dominates.

**Acceptance**

Compare emitted bytes, framework receipts and failure order. Count projection passes, digest calculations, intermediate parses and unchanged section copies. Promote each stage independently after matched node and command timing.

[Planning record](../../plans/optimization/compiler/incremental/13-project-and-assemble-packages-once.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/13-project-and-assemble-packages-once.md)

Source entry points to recheck

- [archon/src/build.rs](../../../../archon/src/build.rs)
- [telos-core/src/toolchain/execute.rs](../../../../telos-core/src/toolchain/execute.rs)
- [telos-core/src/incremental/engine.rs](../../../../telos-core/src/incremental/engine.rs)
- [telos-core/src/modules/package_artifact.rs](../../../../telos-core/src/modules/package_artifact.rs)
- [telos-core/src/modules/package_executable.rs](../../../../telos-core/src/modules/package_executable.rs)
- [telos-compiler-artifact/src/container.rs](../../../../telos-compiler-artifact/src/container.rs)
