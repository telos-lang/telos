# Post-ACQ-004 — recorder, Universe bootstrap, signature formation

**Scope:** first implementation slices plus debug attribution. No new release build or release certification. Previous ACQ-004 release evidence is retained unchanged. Source is the existing dirty const-data worktree, including uncommitted ACQ-004 and pre-existing observability/other changes. Do not claim isolated release improvements from these samples.

Evidence: [2026-12-08-post-acq004-priorities-debug](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-post-acq004-priorities-debug/). Candidate debug binary SHA-256 `8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c`. Universe SHA-256 `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`. Pre-change debug binary saved separately; no matched timing A/B was run in this slice.

## 1. Recorder timestamp consistency

`telos-observability/src/context.rs` now derives duration from two offsets relative to the same recorder clock origin, rather than combining a start offset with a separate elapsed clock sample. Regression creates 8,193 nested/sequential spans and asserts exact containment and no sibling overlap. Passed. No analyzer tolerance relaxation. All six new initial-phase reports pass `analyze_callable_body_attribution.py --check`; zero overlap, detached time, and exclusive-wall error. Old release reports remain historical raw evidence with 1–42 ns violations; they were not rewritten.

## 2. Universe bootstrap

`archon/src/toolchain.rs` no longer reads and parses the container separately just to recover its digest. Use `LoadedUniverseArtifact::artifact_digest()` after the authenticated load. This removes the historical 52–57 ms release digest phase and eliminates digest/load path-replacement inconsistency. Actual latency reduction is not separately certified. The loader still parses, authenticates, validates, enforces allocation bounds, materializes, and publishes the complete loaded artifact. All six new reports lack the redundant digest span.

Added detailed-only subphase scopes for compiler staging, module and semantic decoding, authority checks, query-image checks and reconstruction, semantic import, metadata, formal image, executable decode and executable validation. The semantic import's existing allocation-checkpoint boundaries now also carry exclusive timed stages. No validation bypass. Keep existing summary phases for historical comparisons.

### Warm debug costs

All values in ms. Parent/subphase inclusive timings are not additive; rows below other than Universe total and section total use exclusive values under the Universe load ancestry.

| Phase | CLI | Measure | WCA |
|---|---:|---:|---:|
| Universe total | 4,543.23 | 4,797.85 | 4,605.41 |
| Section validation/materialization total | 1,930.36 | 1,944.69 | 1,996.15 |
| Executable validation | 2,178.93 | 2,201.70 | 2,157.95 |
| Module execution authority | 688.71 | 657.87 | 692.20 |
| Callable analysis import | 365.92 | 370.34 | 377.59 |
| Semantic decode | 196.18 | 198.31 | 201.50 |
| Query image reconstruction | 187.23 | 253.93 | 187.50 |
| Query structural fingerprints | 114.74 | 131.74 | 114.13 |
| Wire semantic validation | 89.10 | 92.59 | 89.73 |
| Container validation | 68.32 | 68.43 | 67.22 |


**Next Universe slice A:** subdivide `telos-core/src/artifact/validate.rs::validate_executable_image` into bounded wire structure/native ABI validation, validation-context construction, coverage/bootstrap/native/class/prototype validation, executable provenance collection, required declarations/canonical roots/semantic pools, proxy/case/acquired-family sites, typed routes, wrapper evidence, static getter certification, and attribute validation. It is now the largest measured component (2.16–2.20 s in debug). Investigate exact authority indexing and duplicate work before changing policy. Do not assume CheckOnly can skip executable validation: capability, testing framework and runtime authority must remain explicit and authenticated. A dedicated compiler-only toolchain capability or lazy executable admission would need a separate compatibility and correctness design.

**Next Universe slice B:** `telos-compiler-artifact/src/module_world_v5.rs::validate_execution_authority` traverses module rows and availability witnesses for each requirement, then traverses requirements for each witness. Worst-case witness/requirement matching is O(R×W) in both directions; module lookup is linear. Candidate indexing by exact importer/dependency/range is plausible, with final full `witness_matches_requirement` predicate unchanged. The bounded index must preserve local/external module distinctions, duplicate identity rejection and source-import witness fallback. Charge its allocations to the existing artifact transaction, use borrowed keys/indices and preserve first failure behavior. No such index has yet been implemented. Coordinate `opt.artifact.io-and-validation-reuse`, including the shared package loader path.

## 3. Declaration contracts and field signatures

`db/query.rs` resolves the source member/function once using a single linear scan with exact owner/side/selector/ordinal; initializer factory IDs retain full equality. Reuse the resolved source for computed-key detection, fingerprinting, and provider formation. `checker/declaration_signature.rs::semantic_contract_for_member_as` accepts the already established exact ID. Two session signature enumerations use the existing batch identity constructor. No new persistent cache or weaker key. Existing repeated lookups were superlinear; the new per-query lookup is linear, not a global per-module index. Remaining class lookup still traverses module statements.

Detailed-only request and stage spans attribute source lookup, preparation, input fingerprint, initializer dependency discovery, reuse validation, formation, and publication. Terminal states are carried from the query to its active stage. The signature phase installs its child context.

| Warm debug metric (ms) | CLI | Measure | WCA |
|---|---:|---:|---:|
| Signature phase total | 2,655.52 | 377.00 | 11,421.31 |
| Contract formation | 1,790.52 | 25.53 | 7,996.16 |
| Field formation | 532.48 | 0.00 | 2,159.06 |
| Combined source lookup | 2.34 | 0.01 | 11.53 |
| Combined preparation | 13.18 | 0.16 | 62.63 |
| Combined publication | 74.34 | 1.13 | 334.15 |


Formation owns ~89% of the WCA signature phase and ~87% of CLI's. The remaining WCA source lookup is 11.53 ms; do not keep optimizing lookup on intuition. Measure has only two contract-request spans under the signature phase, most requests occur elsewhere: its signature phase is not fully explained by the two query providers.

**Leading source hypothesis:** `CheckingContext::new` in `checker/context.rs` builds a fresh SurfaceDispatchResolver, scans NATIVE_SURFACES, imports the whole native catalog if available, and ensures core object tests before constructing the context. Both normal declaration contract and field providers call it per provider execution. This can dominate even trivial signatures. `types/native.rs::register_native_surfaces_with_fingerprint` sorts records and constructs native surfaces, dispatch and type/parameter facts; `new_with_dispatch_ref` avoids that registration but still clones member surfaces for tracking. Instrument context setup/native import vs actual contract/field formation first. A reusable session-owned native dispatch view must retain the exact native-only/provisional authority of the existing constructor (do not indiscriminately pass the broader evolving session dispatch, which could introduce new formation observations). Prove stable TypeStore lineage, declaration/native-catalog identity, core object tests, dependency/diagnostic equivalence, and no stale views. Separately measure generic owner/local bindings, evidence composition, annotation formation and initializer inference. Field initializer discovery is small in this matrix, not proven small for inferred-property-heavy workloads.

## 4. Validation

All six benchmark commands succeeded; all six detailed initial phase reports passed strict structural validation; warm whole-session body request/recompute counters retain the preceding release counts (CLI 263/255 plus 8 blocked, WCA 990/907 plus 83 direct reuse, Measure 362/358 plus 4 direct reuse). This is behavioral smoke, not full semantic product parity. Ecom not sampled in this drilldown. No observer-off repetitions, no production build, no release claims. See regression logs in evidence and exact source diff/status. The pre-ACQ-004 historical release files are unchanged. Remaining deeper optimization and Q3/ACQ-002-B gates are open.


### Completed regression results

- Instrumented Archon check and debug build succeeded.
- Recorder epoch regression: 1 passed.
- Exact source ordinal equivalence test: 1 passed.
- Selected semantic integration tests: 26 passed, 0 failed (51.58 s; 2,818 filtered). Includes typed route arms, computed Record-key formation, constructor identity, conformance, revision locality and cancellation.
- All six fresh-process reports passed the strict initial-phase analyzer. The additional loader/signature/import spans also showed zero parent-boundary violations and sibling overlap (18,286 checked spans).
- Changes remain local and uncommitted; ACQ-004 and unrelated pre-existing worktree changes remain separate qualification concerns. Disk headroom was about 2.6 GiB at completion. Non-observability feature compilation, hostile artifact regression matrix, Ecom and matched release A/B remain unverified.
