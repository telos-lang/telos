# Exact runtime intrinsic registry bootstrap projection

Date: 2026-12-08. Branch feat/const-data, base 89fa9338f; dirty candidate. Focused debug qualification only.

## Root cause and authority

The registry's first initialization in artifact-backed Ecom checks calls the full canonical Universe semantic baseline solely to obtain callable identities for native intrinsic bindings. New track_caller and authority span tags attribute D0-build to telos-core/src/modules/semantic_lowering.rs:5143, and D0-check/E2 to telos-core/src/artifact/validate.rs:7509. Before this instrumentation the timeline could not resolve the caller.

Independent reference dump: 51 callable bindings, 43 primary and 8 typed arms. Source contribution order, not catalog iteration order, assigns CallableLocalId: Number add/sub/mul Int 0 Float 1; mod and floor division Int 0 only. Native catalog remains authoritative for operation, shape, domain and lane contract. Do not accept arbitrary imported native_id as authority.

Implemented a bounded verified projection in telos-semantic/src/runtime_intrinsic.rs, guarded by full Universe source digest 34c616e5051d3f52b748e94f4aeac4ebd8613da310cfc153c9c4777ba2c2d3da and native catalog fingerprint [23,205,230,71,14,79,1,85,232,51,74,127,178,170,216,140]. Only exact non-rest catalog signatures and recognized typed ordinals are projected; duplicate keys or count mismatch reject. Any revision/catalog mismatch falls back to canonical semantic construction. Embedded provider source digest is generated at build time with the same artifact framing; live provider hashes its actual immutable source snapshot. Existing source-read denial remains respected; this does not solve strict source-free live toolchains. Source digest computation shared with universe artifact store; incomplete source reads no longer silently produce a partial stamp. No wire format or ABI change.

## Verification

Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/intrinsic-registry-20261208-063924/. Candidate Archon d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e; predecessor d92bf968c06bffacfc107cfa58e9770fc293841c955e0fb43a44d2c22233ed27; Universe unchanged 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8. Debug build succeeded. Build script executed separately for embedded source mode, generated exact source stamp. Direct standalone Rust differential probe linked against candidate libraries compared complete sorted callable bindings and every catalog native-key lookup: PASS 51/51 on canonical source (70.439 ms including process-cold source digest); PASS 51/51 on comment-edited live source with original semantic fallback (1033.479 ms, baseline 993.615 ms). Unit regression added (source/catalog drift, missing stamp, parity), cargo test not run due to disk pressure. Embedded runtime build/source-denied tests not run.

Initial sandbox setup failed ENOSPC copying historical .telos state before deleting it. Shared copy helper now accepts include_state=False for callers that immediately clear state (Ecom state matrix and Measure parity); only package-root generated directory is excluded, existing benchmark default preserved. Retry passed strict historical restore assertions. No user build targets cleaned. Timings are single-sample sequential detailed debug runs, not controlled release qualification.

| Scenario | Previous wall ms | Candidate wall ms | Previous registry ms | Candidate registry ms | Bodies recomputed |
|---|---:|---:|---:|---:|---:|
| D0 build | 41792.667 | 44893.549 | 1011.795 | 32.093 | 1181 |
| D0 check | 6632.844 | 5972.440 | 1041.336 | 12.225 | 0 |
| E2 private dependency edit | 21645.876 | 19408.860 | 1007.419 | 10.564 | 689 |
| E2 restored | 7768.504 | 6017.827 | 1089.313 | 31.396 | 0 |

Candidate all 4 exit zero, zero canonical baseline builds, unchanged body counts and semantic update counts (4/0/2/0), restored exactly one historical generation and zero captures. D0 build slower despite registry improvement; do not generalize wall-time gains or infer net regression from single samples. Warm check registry 85.2x reduction, restore wall 22.5% reduction.

## Remaining work

The full-source stamp and eight ordinal coordinates are manually maintained verified data; source edits (even comments) disable the fast path until requalified, and semantic producer changes require rerunning differential gates. Prefer producer-generated intrinsic identity receipt or structurally proven narrow identity extraction for future generalization; do not silently loosen guard or declare closed. Run focused semantic unit suite, hostile artifact intrinsic authority tests, embedded runtime under TELOS_DENY_SOURCE_BOOTSTRAP, live arm reorder/catalog drift and repeated release A/B. T0154 release qualification and ACQ-002 Phase B remain open. Next profile repeat artifact admission and provenance forwarded-authority/capture indexing without compromising ordinary validation.
