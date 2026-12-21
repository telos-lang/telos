# Native context, executable validation, and runtime authority — next iteration

## Scope and provenance

Local uncommitted changes atop the existing dirty ACQ-004 worktree. No release build, no commit or push. Previous release evidence unchanged. Debug binary SHA-256: `2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9`. Previous debug binary: `8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c` (preserved as `archon.before-authority-index-8a86209b82f1`). Same Universe digest `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`. One cold and one warm WCA debug sample; not statistically qualified A/B or production release. Evidence: [2026-12-08-context-executable-authority-debug](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-context-executable-authority-debug/).

## 1. Indexed runtime execution authority — implemented

`telos-compiler-artifact/src/module_world_v5.rs` now builds budgeted sorted borrowed module and witness indexes plus a matched-witness vector. Both Universe and package loader paths pass their existing allocation transaction to the new API. Full exact witness predicates, original requirement/witness order for acceptance, eager dependency admission, reverse witness check, source-import fallback and local/external identity distinctions remain. Index keys use borrowed stable module references and source range coordinates; sort_unstable avoids additional heap allocations. Candidate scans remain potentially quadratic within one bucket, not globally across unrelated witnesses. The new temporary allocations debit the cumulative budget; legacy public API uses a default bounded ledger.

| WCA debug phase | Before cold ms | After cold ms | Before warm ms | After warm ms |
|---|---:|---:|---:|---:|
| Runtime execution-authority validation | 654.051 | 11.001 | 692.202 | 10.750 |
| Universe load | 4374.262 | 3830.103 | 4605.407 | 3767.443 |
| End-to-end command | 23622.029 | 23429.106 | 25601.246 | 22280.571 |

Measured phase reduction ~98.3% cold and ~98.4% warm, ~59.5x and ~64.4x respectively. End-to-end changes cannot be attributed solely to this index (sample variation, additional instrumentation, dirty provenance).

Focused V3/V5 differential test passes for valid/missing/range/ownership cases and zero allocation budget. Initial oracle compared full error strings, incorrectly conflating V1 and V2 diagnostic encodings; corrected to compare rejection category. Full round_trip_test: 22 passed, 2 failed: legacy_world_decodes_class_instantiation_as_unavailable_not_concrete (V17 item budget), type_form_identity_operations_require_v41_and_round_trip (55 != 41). Neither failure exercises the new indexed function as far as inspected; baseline provenance is not independently verified. Keep both open. Further gates: external references, multiple witnesses per candidate key, eager requirements with witnesses, source-import fallback, exact allocation budget failure, hostile artifact and package admission suite.

## 2. Native context setup — measured dominant semantic hotspot

New detailed-only spans split signature provider context construction, native availability scan, native dispatch construction, final context initialization and actual signature formation. Restricted to descendants of the signature phase:

| WCA debug | Cold ms | Warm ms |
|---|---:|---:|
| Signature phase total | 9965.958 | 9673.285 |
| Native availability | 2633.882 | 2583.106 |
| Native dispatch | 6155.836 | 5989.034 |
| Context initialization | 48.788 | 45.069 |
| Remaining actual signature formation | 464.641 | 437.694 |
| Publication | 294.942 | 262.152 |

769 native context constructions in each sample: 567 contract, 157 field, 45 outside those request scopes. Native availability plus dispatch = 8572.140 ms warm, 88.61% of entire signature phase. Native dispatch alone 5989.034 ms, 61.91%. Native dispatch warm: contract 4416.466 ms, field 1231.009 ms, other 341.559 ms. Context setup is a confirmed dominant hotspot; do not continue optimizing source lookup or actual formation before removing the repeated native setup.

Implementation target:
- First slice: retain existing signature API, introduce internal variants accepting a revision/phase-local native dispatch authority. Factor fresh native-only dispatch construction out of CheckingContext::new and use the existing borrowing constructor (copy-on-write if mutation is required). Do NOT substitute session-wide evolving dispatch, which exposes different surface authority to type formation. Preserve incomplete-native fallback and exact resolution of native owner names, including resolver/projection-specific differences.
- Availability checks currently iterate NATIVE_SURFACES per context and repeatedly resolve identical owner names. Deduplicate owners and cache completeness only under exact stable resolver/declaration environment or a session-owned receipt; do not assume all modules have identical shadowing/visibility.
- Native registration uses current TypeStore and DeclarationTypeTable, not resolver/module after completeness check. However intern_type_parameter refreshes current parameter mapping and source coordinates. Before eliminating re-registration, prove current native generic binder identity and source state remain equivalent (or replay minimal binding restoration). A TypeStoreId alone is not a freshness witness; store clones may diverge. Keep reuse within explicitly fixed store lineage and declaration authority; fallback on mutation or changed native owner facts. Do not cache across arbitrary sessions or revisions.
- Lazy construct the native-only authority on first actual miss; ensure core Object/Class projections once; preserve original source/projection/native signature diagnostics and dependency observations. Profile 45 other contexts separately; do not claim all 769 eliminated by optimizing only two signature providers.
- Compare cold/incremental exact products, generic native callable binders, shadowed owner names, missing native core, module-value edits, initializer inference, conformance and source relocation. Counters should show actual construction vs borrowed use; detailed spans should expose remaining native-availability checks.

Native reuse itself is not implemented in this slice; disk headroom ~1.4 GiB prevents another safe build/qualification round.

## 3. Executable validation — measured precise hotspots

New detailed-only subphases preserve all existing validation checks. Warm WCA debug:

| Subphase | ms |
|---|---:|
| Entire executable validation | 2039.551 |
| Wrapper evidence | 1045.362 |
| Executable provenance | 832.290 |
| Prototypes | 82.775 |
| Semantic roots | 37.828 |
| Validation context | 11.053 |
| Classes | 8.997 |
| Wire structure/ABI | 6.797 |
| Coverage | 5.773 |
| Routes | 3.215 |
| Sites | 0.802 |
| Static getter certification | 0.018 |

Wrapper and provenance stages own ~92.1% combined. Wire-validation duplicate work is negligible in these samples; do not prioritize its removal.

Concrete wrapper target: `telos-core/src/artifact/validate/wrapper.rs::collect_wrapper_body_evidence` scans callable signatures for six owners and `derive_wrapper_body_evidence` scans all activations for each wrapper candidate. It currently constructs `stable.clone()` while comparing each activation's lexical caller. Build a single borrowed exact stable-callable index of validated method-body provenance (not nested lexical closures), retaining ambiguity, then perform the same normalization/attribute checks for the unique candidate. At minimum avoid clone per comparison via borrowed pattern matching. Use existing callable owner indexes for the six owner families if supported; preserve final BTreeMap canonical ordering and uniqueness. Index should be bounded by activation count and allocation policy. Verify duplicate body provenance, nested closure exclusion, missing body, stale attributes, interception, wrapper certificate exactness, and native fast-path semantics. Do not omit evidence or validation because CheckOnly happens not to execute code. Provenance itself needs a separate per-stage traversal/cost audit; do not conflate with wrapper indexing.

## 4. Qualification and next sequence

Instrumented cargo check and debug build passed. WCA cold/warm both exit 0, strict initial-phase analyzer passes both, callable-body request/recomputed/direct-reuse counts unchanged (990/907/83). No release build. Broader artifact round-trip defects and unverified hostile/feature-off/package loader tests remain. All sources local/uncommitted; no pending build or benchmark command from this iteration at completion. Preserve compiled targets, raw reports and prior binaries; no cargo clean.

Priority: native-context reuse, wrapper provenance index, then provenance collection analysis. Execution-authority index ready for broader correctness and release qualification; do not claim certified production gain yet.
