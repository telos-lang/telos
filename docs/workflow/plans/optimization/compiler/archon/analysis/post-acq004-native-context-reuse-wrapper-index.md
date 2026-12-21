# Signature-phase native context reuse and indexed wrapper provenance

Date: 2026-12-08. Local worktree `feat/const-data`, HEAD `89fa9338f45d5be29527602568db8453853e3abb` plus recorded uncommitted source. Debug binary SHA-256 `a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437`; preceding WCA binary `2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9`; earlier CLI binary `8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c`. All use Universe `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`. [Candidate evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/), [prior WCA evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-context-executable-authority-debug/), [prior CLI evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-post-acq004-priorities-debug/). Single state-cold and state-warm debug samples, not release-certified nor isolated clean-source A/B.

## 1. Implemented native authority reuse

`checker/context.rs::NativeSignatureContextCache` is private to the crate and constructed for the signature phase of one candidate workspace update. It immutably borrows the declaration table and only receives that phase's one append-only working TypeStore. It separates complete and incomplete native authority, rechecks native availability using the actual request resolver and module, deduplicates catalog owners in first-occurrence order, and constructs each needed native-only dispatch lazily. There is no cross-revision cache, broader session-dispatch substitution, unsafe pointer or global mutable state. The globally retained distinct owner list contains only static catalog metadata.

The cached native import report supplies the ordered callable-owned generic binder registrations. On reuse replay `intern_type_parameter` with native metadata and no source attachment; verify returned IDs match cached IDs. Store identity/count guards supplement the explicitly scoped canonical-prefix invariant, not replace it. Fallback rebuilds the entry on mismatch. `CheckingContext::new_with_dispatch_ref` provides immutable access and existing copy-on-write behavior. Existing public signature query entry points remain unchanged; private cached variants serve the four signature-phase query callsites and module-function route formation. Inferred initializer queries still use their existing formal dispatch. Cache lifetime ends before the next semantic phase.

The standalone checking constructor also deduplicates availability owner probes, but does not cache semantic authority. Native availability is not memoized across module/resolver scopes; residual work remains. New detailed-only `checker.context.native_dispatch_reuse` spans carry hit status and binder replay wall.

### Measured results (milliseconds)

| WCA phase | Before cold | After cold | Before warm | After warm |
|---|---:|---:|---:|---:|
| Signature phase | 9965.958 | 932.818 | 9673.285 | 927.573 |
| Native availability | 2633.882 | 425.826 | 2583.106 | 436.537 |
| Native dispatch construction | 6155.836 | 7.921 | 5989.034 | 7.427 |
| Reuse and binder replay | — | 43.393 | — | 42.534 |
| End-to-end | 23429.106 | 13470.885 | 22280.571 | 13131.913 |

Native setup warm 8572.140 -> 486.498 ms; signature phase 90.41% reduction, 10.43x. 769 native constructions -> one; 768 hits in each WCA sample. CLI signature phase warm 2655.521 -> 243.897 ms versus earlier debug binary; 213 contexts, 212 hits and one construction; end-to-end warm 11281.548 -> 7781.490 ms, includes intervening changes. All four commands exit 0, strict analyzer passes; WCA request/recompute/direct-reuse 990/907/83 and CLI request/recomputed/blocked 263/255/8 unchanged. No snapshot spans returned. Native setup reduction is a measured phase gain, not production latency certification.

Focused cache test uses full canonical Universe fixture, 21 native binder registrations, deliberate current owner/index mapping replacement, complete/incomplete resolver separation, borrowed table identity and equality of fresh vs cached surface product fingerprints. Passed. Initial test-only compilation issue (DeclarationSurface lacks PartialEq) corrected by comparing canonical fingerprints; initial standalone bootstrap fixture lacked the full native environment and was replaced with the canonical fixture. Both earlier logs retained. This verifies binder currentness but does not independently mutate source attachment in the test. Further gates include full semantic/hostile matrices, exact product parity and feature-off/release builds.

## 2. Wrapper method-body provenance indexing

`telos-core/src/artifact/validate/wrapper.rs` builds a compact scratch vector only for semantically eligible targets; sorts by exact stable callable key and original order; traverses activations once and binary-searches the candidate range. Exact method installation receiver authority and actual body prototype are required, excluding nested lexical closures. Absent/unique/ambiguous matches retain prior behavior. Candidate scratch uses fallible reservation, with streaming fallback; the vector is bounded by eligible candidates, not a copy of activations. This slice adds no new cumulative artifact allocation ledger debit; the executable validator's scratch memory policy remains a follow-up. Stable callable comparison no longer clones per activation. Final normalization, digest, anchor, attribute and certificate checks are unchanged. The old streaming collector remains a differential oracle.

Targeted `wrapper_body_evidence_binds_installed_bytes_getter_and_rejects_mutations` passes, including identical indexed/streaming output for the admitted image and mutated lexical caller provenance, plus pre-existing hostile certificate/recipe mutations.

| WCA wrapper phase | Before | After |
|---|---:|---:|
| Cold | 1046.832 | 1287.240 |
| Warm | 1045.362 | 1004.037 |

No independently demonstrated wrapper wall-time win. Warm modest reduction and cold increase mean structural improvement alone is supported. Do not treat candidate indexing as having eliminated the ~1s phase. It is still possible the original repeated scan contributed a small portion obscured by sample variation.

## 3. Next investigation — second Universe bootstrap

`runtime_intrinsic_wrapper_target` calls `RuntimeIntrinsicRegistry::canonical()`; its OnceLock initializer calls `canonical_universe_semantic_baseline()`, which builds a source-derived semantic baseline on first access via `CanonicalUniverseSemanticBaseline::build_with_provider`. This is source-confirmed; whether that first call dominates the wrapper phase remains a hypothesis. Instrument first-time registry initialization, canonical baseline build, semantic target selection, activation matching and normalization independently. A fresh process is essential. Do not optimize trust by treating an arbitrary admitted signature as canonical native authority.

Potential solution: an explicitly validated native-key/callable binding receipt derived from the already admitted canonical artifact, or a narrowly proven metadata-based exact getter binding path. Keep exact callable identity, local ordinal/typed-arm identity, canonical owner/side/selector and native catalog ABI/shape checks. Differential test against existing trusted canonical registry and reject hostile native anchor, altered callable ID, wrapper attributes and ambiguous body provenance. Do not add a generic registry seeded from user-supplied artifacts. Preserve runtime fast-path certificate authority and complete loader validation.

Remaining WCA warm debug costs: Universe load 3970.550 ms, executable validation 2047.027 ms, wrapper evidence 1004.037 ms, provenance 889.645 ms, signature phase 927.573 ms, native availability 436.537 ms. Prioritize registry/bootstrap attribution, then executable provenance dataflow, then exact resolver-scoped availability receipts if still material.

## 4. Qualification

Instrumented Archon check and build passed; four debug reports and two new focused regression tests pass. No release or feature-off build, no full matrix, no claim of isolated clean-source A/B, no commit or push. Further semantic regression results recorded below.

Selected semantic integration suite: 26 passed, 0 failed, 2818 filtered out (49.79 s). Native cache and wrapper differential tests also passed (28 focused tests total). Remaining gates: full suites, hostile authority variants beyond targeted test, feature-off build and matched release qualification. Available disk after verification: 7.4 GiB. No build/benchmark from this slice remains running.
