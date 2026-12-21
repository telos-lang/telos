# Exact historical generation restoration

Date: 2026-12-08. Branch feat/const-data, HEAD 89fa9338f; existing dirty worktree retained. Owner: opt.compile.package-build-scheduling-and-incrementality, not a duplicate ticket. Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/historical-generation-reuse-20261208-062527/.

## Cause and authority boundary

The prior Measure artifact parity correction established that A → B → A reconstruction restores exact artifact bytes and lets Ecom skip its root semantic check. However, Measure still rebuilt 327 callable bodies. The state layout already retains generations/<BuildKey>/manifest and immutable content-addressed objects; the engine only loaded current/<profile> and never queried the exact newly computed key. Index/<profile> is presently only the current key, not an index of all historical keys. collect_garbage(keep) retains current generations and recent generation directories; no new retention policy or storage cleanup is needed for an opportunistic exact lookup. Existing GC implementation does not reclaim unreferenced objects and has no automatic call in the examined build path; separate storage issue.

## Bounded implementation

In IncrementalBuilder::build_inner, after current source scanning and BuildKey computation, try a different retained generation directly by key before stage selection. Only the typed independently validated path enables the lookup (production package and Universe producers). Legacy compiler callbacks, including untyped dummy compilers, keep their current-only behavior. Force-cold bypasses the lookup. A valid current manifest must exist; recovery of history with missing or invalid current state is outside this slice.

Use exact_generation_matches for both historical and current exact hits: directory/build key, package name/namespace/version/profile, all five producer families, complete module fingerprints, full dependency name/artifact/interface tuples, artifact listed in manifest objects. Verify stored bytes at the named digest, invoke ordinary typed admission. Production package admission checks executable authority, artifact header source provenance versus manifest, canonical framework receipt restrictions, exact Universe and dependency admission; the same pre-existing source-to-manifest trust model applies. This is not a cryptographic attestation that a maliciously rewritten but internally coherent manifest was produced from the current source. No broad cache trust boundary changes. Historical failure falls through to ordinary stage selection; the validator now uses FnMut so it can independently reject historical data then admit the current warm prior. No evidence graph loads, semantic reconstruction, new artifact or manifest publication on hit.

Commit current pointer using existing failpoints, then update index and projection. Report Restored, preserving source-change stats and zero compiler recomputation/lowering. Existing artifact_written convention tracks candidate publication, not repair of projection. No directory enumeration, state/schema bump or new receipt store. A fully written and admitted candidate left by a previous pre-commit crash may be reused on a later explicit exact build; it never changes current merely by existing. No check-only historical probe change in this slice.

New counters: historical_generation_lookup_count, historical_generation_restore_count, historical_generation_reject_count. Lookup count includes absent candidate; reject count records decoded manifest candidates rejected by inputs, missing/corrupt object or ordinary admission; unreadable/missing manifest is a lookup miss.

## Verification

Two focused tests passed, then 15/15 non-live-Universe incremental integration tests passed (one configured Universe-writing test deliberately skipped). Rejection fixtures include missing/corrupt object, ordinary admission failure, wrong package version, dependency digest and lowering producer, eviction and forced cold. Restoration covers repeated A/B toggles, pointer/byte identity, no compiler call, zero rebuilt modules, no candidate publication, pre/post-commit crash and recovery. The larger package parity test has an updated expected disposition for restoring the module-removal state, but its full suite has not yet been run.

Candidate Archon debug SHA-256 d92bf968c06bffacfc107cfa58e9770fc293841c955e0fb43a44d2c22233ed27; preserved Universe SHA-256 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8. Build succeeded in 53.05 s. All benchmark source edits occur in isolated sandboxes.

Scripts enforce actual historical restore count and zero semantic/callable recompute after reversion. measure_artifact_parity.py adds --evict-original-generation to ensure the previous parity regression still exercises actual reconstruction, rather than passing due to the new exact cache hit. --require-historical-restore checks the distinct cache path. Ecom focused driver records counters and verifies root no-op and historical dependency restoration.

## Open limits

Release timing qualification and T0154 remain open; single debug runs are not release or statistically robust speed claims. Historical semantic check-only lookup, history retention/GC object reclamation, concurrency stress specific to restoration, full package parity suite, same-size hostile input and fully forged manifest authority are separate qualification items. No release rebuild or cleanup. No commit/push.


## Ecom and Measure candidate measurements

| Ecom scenario | Wall ms | Semantic updates | Bodies recomputed | Historical restores |
|---|---:|---:|---:|---:|
| D0-build | 41792.67 | 4 | 1181 | 0 |
| D0-check | 6632.84 | 0 | 0 | 0 |
| E2-private-dependency-body | 21645.88 | 2 | 689 | 0 |
| E2-private-dependency-body-restored | 7768.50 | 0 | 0 | 1 |

All four commands passed, strict counter assertions passed. Ecom reversion 14,656.40 ms in prior parity-fixed debug candidate → 7,768.50 ms (1.89×, 47.0% wall reduction). 327 → 0 body recomputations. The prior Measure artifact hash, generation, and Ecom root pointer are restored. No incremental evidence graph loaded on this path. Fresh process toolchain/Universe load still 3,146.50 ms; registry initialization 1,089.31 ms; callable-analysis imports 1,102.14 ms across nine spans; package.check 1,715.86 ms. Inclusive spans overlap; do not sum. Unchanged check 6,632.84 ms. New ordinary edited check is 21,645.88 ms vs prior 19,368.12 ms, so no claim of speedup on changed inputs; single samples cannot separate added lookup cost from noise.

Measure with history retained: strict five-stage byte parity, reversion 4,476.30 ms, one historical restore and zero semantic updates/body recomputations. Same corrected object digest dfa9acd8984a73efd8e6ada345be0f83a023b34fcf21d39aa965815c2eac7f2f as prior candidate. Actual reconstruction is tested separately with original manifest evicted.

## History-independent reconstruction parity

Both five-stage Measure experiments passed all strict assertions (10 successful builds total). Retained history restoration: 4476.30 ms, 0 semantic updates, 0 recomputed bodies. With exact original manifest deliberately evicted: 12465.31 ms, 1 semantic update, 327 recomputed bodies. Same candidate, same source and Universe; 2.78× wall-time ratio. Every reverted and independent cold artifact has SHA-256 8189f6b8b88050c06d682c1f647a7b24b6c018be58f52180ada03a2f81e3af8c. The historical fast path does not mask the previously fixed serialization defect.
