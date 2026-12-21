# Ecom check critical path — 2026-12-08

## Provenance and scope

Worktree feat/const-data, HEAD 89fa9338f45d5be29527602568db8453853e3abb, substantial pre-existing dirty source/docs. Preserved release SHA-256 ad0f471f039532715f0dca34368423f9256013749e2795ca4f4c12257961cbfa; Universe 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8. Debug baseline executable 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8 matches the previous detailed debug matrix. Both dedicated build targets preserved; no cargo clean or release rebuild. Initially 5.1 GiB free. All benchmark state isolated by the existing harness.

## P0 release attribution

Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/ecom-release-drilldown-20261208-020140/. One cold and one warm sample, both successful. Wall 19,009.23 / 3,965.15 ms. Report command durations 18,935.90 / 3,912.37 ms. Prior observer-off release 18,552 / 3,797 ms is contextual, not a controlled overhead estimate. Single observations do not establish variance.

| Phase | Cold ms | Warm ms |
|---|---:|---:|
| Graph capture | 9127.85 | 0 |
| Semantic update | 4289.86 | 1238.33 |
| Root package check | 1792.67 | 1806.63 |
| Universe load | 1118.93 | 1112.76 |
| Body-session revalidation | 1059.48 | 501.06 |
| Pure callable checker | 1300.93 | 383.20 |
| Native dispatch | 630.84 | 169.36 |
| Dependency admission | 462.70 | 339.93 |
| Canonical intrinsic registry | 308.76 | 288.81 |

Inclusive scopes overlap. Graph capture spans: 1,022.01, 4,770.20, 3,335.63 ms. The reports lack owner tags. Source reconstruction of the standalone resolver is deterministic: root NodeId(0), manifest normal dependencies in BTreeMap alias order (hypothesis, measure, testkit), hypothesis -> testkit, DFS postorder -> testkit, hypothesis, measure, ecom. Builder iterates that order, filtering the dependency closure. Therefore the three spans map by reconstructed order to Testkit, Hypothesis, Measure respectively, not by duration guess. Direct per-span owner attribution remains a tooling gap. Root check is ~1.8 s in both samples. Dependency freezing precedes root check (archon/src/build.rs::build_dependencies / build_libraries / freeze); normal library artifacts require full capture, unlike CheckOnly. Cold graph capture is 48.2% of command wall. Key conversion sum 5,363.34 ms; dependency conversion 3,452.82 ms; node capture 8,765.89 ms; 5,280 key candidates, 5,232 completed nodes, 3,909 pre-dedup edges. Samples have differing populations, so no claim of exact exclusive partition.

## P1 implementation

T0154 (opt.incremental.source-revision-identity-reuse). Source-confirmed fallback: stable owner -> project -> revision_fingerprint -> recursively enumerate/sort/read/hash source tree. Keep exact existing digest and authority selection. SourceRevisionReceipt is allocated per graph capture, lazy per resolved project, used only in the source-artifact fallback. Existing publishing overrides (explicit and ambient aliases), resolver-owned immutable package authority and logical query fingerprints remain ahead of it. Uncached callers still compute directly. A final revision check detects persistent changes while exporting; an empty optional evidence graph prevents green hits from inconsistent keys. This does not guarantee an atomic snapshot, cannot detect all mutate-revert races, and does not repair preexisting source-discovery/publication TOCTOU.

Measured counters use the existing fingerprint routine with file/byte statistics, not a different hash. Detailed graph reports split node capture and ordering; the latter no longer has the old lazy-iterator semantics, so compare package.incremental_graph across versions. Miss + hit counts reconstruct prior fallback request frequency for identical workload/authority paths, not an independently instrumented baseline. Verification scans are separate. Non-observed path still streams into the existing canonical assembly.

Candidate evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/ecom-source-revision-reuse-20261208-020537/. Debug compile, tests, and detailed Ecom matrix completed.

## P3 exact no-op root check — source investigation

Existing ACQ-002 Phase A already owns build -> check reuse. check_package_with_state realizes the graph, constructs the same incremental inputs and probes existing state; engine checks profile, producer families, module fingerprints, exact dependencies, object digest, and current admission. On miss, check_package_from_resolved_graph returns success without publishing a root generation. PackageCaptureMode::CheckOnly exits before documentation/graph and retained image. Thus repeated successful check-only commands have no durable root artifact for the existing probe. No new duplicate freshness ticket. Phase B remains gated: existing compiler-only writer uses ProgramCompiler::project_analyzed_for_package_image, which constructs lowering-related metadata roots. Benchmark its publication and read/admission cost before choosing a durable authority design. Do not trust an unsigned green receipt or replace full build state.

## Remaining ordering

1. P1 focused verification complete; broader mutation/authority tests and release certification remain open.
2. Defer stable-key interning and graph structure changes: candidate graph residual is only 127.46 ms debug, actual ordering 4.98 ms.
3. ACQ-002 Phase B: isolate check -> check versus build -> check, and assess compiler-only publication.
4. Warm release floor: Universe load 1.113 s; root check 1.807 s; registry 0.289 s nested; dependency admission 0.340 s. Investigate fixed bootstrap and admission after graph optimization, then body revalidation and native contexts.
5. Release requalification, edited-source matrix and full regression remain open. Nanoid and legacy schema issues remain separate.


## P1 measured candidate results

Candidate debug SHA-256 d45e01a3d7036ea49f44c0dd6fbc53785994c1d7513e4111c1906388862b75ad. Previous debug binary preserved as archon.before-ecom-graph-20261208-020537, SHA-256 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe unchanged. Both debug samples pass. The baseline is the historical matching binary/profile/workload, not a fresh interleaved repeat.

| Metric | Previous debug | Candidate debug |
|---|---:|---:|
| Cold process wall ms | 58555.07 | 34744.76 |
| Cold instrumented command ms | 58386.03 | 34559.13 |
| Warm process wall ms | 11938.61 | 11966.21 |
| Warm instrumented command ms | 11862.82 | 11885.32 |
| Cold graph total ms | 24211.12 | 127.46 |
| Cold stable query key samples | 5280 | 5280 |
| Completed nodes | 5232 | 5232 |
| Dependency edges before canonical dedup | 3909 | 3909 |
| Cold semantic update ms | 17974.79 | 18066.80 |
| Cold root package check ms | 6829.39 | 6703.27 |

Graph capture -99.47%, 189.95x speedup; cold command -40.81%. Remaining semantic time comparable. Candidate graph spans 29.846 / 55.655 / 41.958 ms (same reconstructed dependency ordering). Split node capture 114.246 ms and ordering 4.980 ms. Stable key conversions 59.784 ms total; dependency conversion 34.224 ms; completed node capture 97.769 ms. Initial revision scans 3 (9.781 ms), reused requests 8914, verification scans 3 (8.169 ms), source revision files 198, bytes 598118, detected mutation 0. Total fallback requests 8917, total actual scans 6. Inferred scan elimination 99.93% relative to prior source fallback behavior, conditional on identical authority-selection paths. No direct pre-optimization fallback counter exists. Aggregate measured counts do not identify individual fallback projects. No release candidate measurement or production speedup claim.

Verification: cargo check -p archon --features perf-observability passed on initial implementation; final candidate cargo build passed. Unit differential/invalidation test 1/1; trusted identity tests 2/2; existing incremental evidence graph suite 7/7. Both detailed Ecom checks pass; scripts/analyze_incremental_graph_attribution.py --check and scripts/analyze_callable_body_attribution.py --check pass for both candidate reports. Candidate harness RESULTS.md heading says Release by existing harness convention; binary is debug. Full suite, explicit unreadable and relocation/alias-specific cases, actual mid-capture discard branch injection, non-observed parity and release qualification are not completed. Keep ticket open.

## Parent attribution from the preserved release

Warm native dispatch 169.36 ms: 68 calls (98.61 ms) immediately under semantic.update.total, 42 (69.02 ms) under initial first pass, one (1.73 ms) under signature context. The signature optimization is not the remaining main owner. Warm revalidation 501.06 ms: 188 first-pass spans (352.32 ms), 53 convergence (82.84 ms), 24 module-body (65.90 ms), inclusive. Warm callable-analysis import 181.36 ms: 88.57 ms Universe (one), 51.08 ms under root action (four), 41.70 ms root dependency admission (three). Need exact digests and relocation contexts to prove duplicates.

Registry initialization 288.81 ms is directly parented by archon.root_action, outside root package.check and Universe load. Same parent in cold. Production candidates include package executable validation/materialization and unconditionally initialized registry in semantic pool projection. The existing span does not identify the exact caller; instrument first-use callsite before changing registry authority. No proof yet that a second source bootstrap can be replaced by admitted canonical signatures without loss of typed arm identity.

## P3 controlled release state matrix (2026-12-08)

Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/ecom-state-matrix-20261208-021434/. Driver: scripts/ecom_check_state_matrix.py. Preserved release and Universe digests as above. Fresh processes, one sandbox, C1 removes package-local state except Testkit while preserving target projections. All ten commands exited zero. One sample per state; no statistical claim.

| Scenario | Wall ms | Capture count | Semantic update count | Graph count |
|---|---:|---:|---:|---:|
| C0 all cold | 19217.47 | 4 | 4 | 3 |
| C1 Testkit ready | 16081.16 | 3 | 3 | 2 |
| C2 dependencies ready | 3764.22 | 1 | 1 | 0 |
| W0 repeated check | 3785.75 | 1 | 1 | 0 |
| W1 build | 11812.38 | 1 | 1 | 1 |
| W1 check after build | 2704.07 | 0 | 0 | 0 |
| E1 private root bench body edit | 3755.77 | 1 | 1 | 0 |
| E1 restored | 2959.34 | 0 | 0 | 0 |
| H1 root object corrupted | 3883.52 | 1 | 1 | 0 |
| H1 restored | 2722.42 | 0 | 0 | 0 |

Root current pointer absent through W0; W1 build creates one and checks do not replace it. E1 changes examples/ecom/src/stress.telos from let _ = priceBatch(10000) to let _ = priceBatch(10001); restore exact original bytes. H1 flips first byte of the only root content-addressed object in sandbox, then restores original bytes. E1/H1 miss and both restorations hit. W0, E1 and H1 each record 362 callable_body_recomputed; W1 exact hit has no semantic query metrics. Prior object reads are 3 for W0/E1/H1 and 4 for W1. This confirms safe exact-hit behavior and missing check-only durable authority, not edited-source locality. Existing full root artifact publication took 11.812 s; using full build as a substitute for check would increase first-check cost substantially. Phase B remains gated on measuring compiler-only publication and independent admission; no unsigned receipt.

The first driver version logs generation pointers and raw perf reports, not decoded artifact digests for every package; the H1 object digest is retained in matrix.json. Updated driver decodes current generation artifact digests for subsequent dependency-edits matrix. Raw query metrics and counters support further attribution; the preserved release does not contain the new revision-scan counters or complete cache-disposition/provider instrumentation. Do not infer full edited-source qualification from this matrix.

Registry initialization in warm preserved trace occurs at 1218.834 ms under archon.root_action, after semantic import completion at 1179.323 ms, before next wire validation at 1652.016 ms. canonical_universe_baseline.build owns 288.484 of the 288.805 ms. Source candidates: validate_runtime_intrinsic_sites and validate package intrinsic provenance in telos-core/src/artifact/validate.rs, semantic_materialize ExactCallable branches and semantic pool export; no exact first caller proven by timeline. First-use caller attribution still required before changing authority.

## Dependency edits — additional controlled release matrix

Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/ecom-dependency-edits-20261208-021719/. Separate sandbox, same preserved release binary and Universe. D0 builds the full root and dependency closure; subsequent commands are checks. E2 modifies the private Measure Dimension.findExponent empty case from 0 to (0 + 0). E3 adds the public Rational.perfMatrixProbe(Int) -> Int callable, without changing existing callers. E4 adds an unused local Slotmap dependency. Each edit is reverted byte-for-byte. All eight commands passed.

| Scenario | Wall ms | Exit | Capture | Semantic update | Graph | Callable bodies recomputed |
|---|---:|---:|---:|---:|---:|---:|
| D0-build | 26807.38 | 0 | 4 | 4 | 4 | 1181 |
| D0-check | 2793.68 | 0 | 0 | 0 | 0 | 0 |
| E2-private-dependency-body | 9279.66 | 0 | 1 | 2 | 1 | 689 |
| E2-private-dependency-body-restored | 9035.52 | 0 | 1 | 2 | 1 | 689 |
| E3-public-dependency-signature | 8923.89 | 0 | 1 | 2 | 1 | 690 |
| E3-public-dependency-signature-restored | 8939.55 | 0 | 1 | 2 | 1 | 689 |
| E4-add-dependency | 4642.76 | 0 | 2 | 2 | 1 | 400 |
| E4-add-dependency-restored | 3846.25 | 0 | 1 | 1 | 0 | 362 |

E2 and E3 each trigger two semantic updates (Measure incremental path and Ecom check); the package.capture.total count does not include every incremental dependency semantic update. The unedited Ecom root still executes 362 bodies on a freshness miss. E4 admits a new dependency and checks Ecom. The retained Ecom root generation is not overwritten by checks.

Important follow-up: Measure's original generation key is restored after E2 and E3, but its artifact digest differs from the original full-build artifact:
- original: 046ce366d01c473ca8df08490477879c258672bc3a9d279268ac67eef3d0a93a
- reverted (both E2/E3): d548e764b3ac4072f0e96820b34170b3e5a01efab53780932e067d22f4ad911c

Consequently exact dependency artifact authority still differs from Ecom's retained root artifact, even after source reversion. This is evidence of a cold-vs-incremental artifact identity difference, not proof of nondeterministic execution or semantic unsoundness. Compare section digests, build modes, relocation and incremental evidence before claiming deterministic artifact parity or considering narrower dependency authority. E4 revert is not an isolated freshness-hit test because Measure already differs; repeat from a clean matching dependency state for that assertion.

All required scenario categories C0-C2, W0-W1, E1-E4, H1 have now been exercised in two isolated release sequences (18 successful invocations, including setup and restoration commands). The extended matrix records exact edit text and decoded current artifact digests; the first sequence records current generation pointers and raw reports. Full per-scenario source hash counts, explicit cache dispositions, provider fanout/locality and interface/graph-section comparisons remain unqualified. This is not completion of Q3 across the corpus.

## 2026-12-08 continuation — Measure identity divergence localized

Independent Measure cold/edit/revert/cold reproduction matches exact prior object digests. Decoded SEMANTIC_WORLD differs only by semantic dependency order in 6 static constants and 9 callable analyses; METADATA differs due to caller-surface/type-test-target root ordinals assigned by native TypeId order. See [differential analysis](measure-artifact-reversion-parity.md). Scoped candidate patch under debug verification.

## 2026-12-08 continuation — intrinsic registry first-use proven

See [intrinsic registry bootstrap](intrinsic-registry-bootstrap.md). Candidate caller tag proves executable validation at artifact/validate.rs:7509 for Ecom checks; semantic lowering at semantic_lowering.rs:5143 on build. All four focused debug scenarios use verified projection with no full canonical baseline build. Registry phase falls from 1.0–1.09 s to 10.56–32.09 ms. All 51 bindings and native keys match reference. Generalization and release gates remain open.

## 2026-12-08 continuation — provenance indexes

See [provenance index analysis](executable-provenance-indexes.md). Ecom unchanged debug wall 5972.440 -> 5275.923 ms; forwarding authority 290.903 -> 29.283 ms; Universe executable provenance 674.376 -> 284.881 ms. Semantic work still zero. Callable-analysis import 9 invocations/980.825 ms remains leading measured fixed subphase; exact digest and relocation-prefix attribution needed before reuse.
