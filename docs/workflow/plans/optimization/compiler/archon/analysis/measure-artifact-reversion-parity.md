# Measure cold/incremental artifact reversion parity

Date: 2026-12-08. Branch feat/const-data, HEAD 89fa9338f, pre-existing dirty source. Ownership: existing opt.compile.package-build-scheduling-and-incrementality / deterministic cold-vs-incremental output acceptance. No duplicate ticket. This investigation does not narrow dependency authority or certify T0154 release performance.

## Reproduction

Driver: scripts/measure_artifact_parity.py. Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/measure-artifact-parity-20261208-060831/. Preserved release SHA-256 ad0f471f039532715f0dca34368423f9256013749e2795ca4f4c12257961cbfa; Universe SHA-256 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8.

Build isolated Measure (no Ecom), repeat unchanged, edit private Dimension.findExponent empty branch from 0 to (0 + 0), restore exact bytes and rebuild incrementally, then remove package-local state in the sandbox and rebuild independently. All five builds passed.

| State | Wall ms | Object digest |
|---|---:|---|
| Cold | 6928.35 | 046ce366d01c473ca8df08490477879c258672bc3a9d279268ac67eef3d0a93a |
| Unchanged | 1804.26 | 046ce366d01c473ca8df08490477879c258672bc3a9d279268ac67eef3d0a93a |
| Edited | 7019.94 | dcbba63aa5a6a53c8846787dbea6e6695134a7b251d91b85902f8fd97c850aa0 |
| Reverted | 7569.98 | d548e764b3ac4072f0e96820b34170b3e5a01efab53780932e067d22f4ad911c |
| Cold again | 7157.33 | 046ce366d01c473ca8df08490477879c258672bc3a9d279268ac67eef3d0a93a |

Reverted generation key equals cold generation key. These exactly reproduce the previously observed Ecom dependency artifact digests. All builds used same sandbox path, preserved executable, Universe, configuration. No statistical timing conclusion.

## Decoded localization

Cold and reverted header source, interface and query digests are identical; executable, module world, query image and attributes payloads are byte-identical. Only SEMANTIC_WORLD (4,287,307 bytes each) and METADATA (792,807 bytes each) differ. The independent second cold build is byte-identical.

The evidence compare.rs uses the existing Rust container and typed semantic decoder, compiled with the preserved debug dependency rlib. Every SemanticWorldV4 field compared, including type graph, structural contracts, signatures, definitions, conformance heads, proof plans, static values, module authority, class facts and static bodies. Six of 87 static_constants and nine of 326 callable_analyses differ. The entire decoded worlds compare equal after sorting just their dependency observation vectors for diagnostic comparison. The first differing rows exchange portable GenericConformance subject ids (70/48 and 72/38 respectively). This is not a change to the dependency set or an assertion about all possible incremental edits.

Metadata JSON decoded via MetadataSectionV1. 348 types in both; twelve rows differ by position; the set of structural fingerprints is equal. 1293 runtime roots in both, same ordered module/key list; 73 rows differ in numeric form ids, and 69 root bindings differ in resolved structural fingerprint (42 caller-surface, 27 type-test-target). All other root changes are numeric relocation only.

## Cause and candidate patch

1. SemanticDependency is natively ordered and GenericConformance includes arena-indexed types. Artifact export relocates identity but previously preserved the original native order. Implement exact portable ordering using the wire encoding of the relocated dependency (StaticSemanticDependencyV1::canonical_order_key). Apply only to measured callable analysis semantic dependencies and static constant authority dependency vectors. Preserve every observation, do not deduplicate. Restore native sorted observation order after relocation on import so native consumers retain their expected ordering. Static definition program dependency vectors were equal in this workload and are outside this bounded slice.
2. ProgramCompiler enumerated two BTreeSet<TypeId> censuses into caller-surface-N and type-test-target-N names. Keep the same key namespace/ordinal format, but assign ordinals by portable metadata structural fingerprint using a separate scratch exporter with matching identity context and profile, before actual metadata pool allocation. Do not use scratch pool indices as keys. Retain existing runtime root maps and recipe rebinding. This uses existing 128-bit fingerprint identity semantics, not a new trust claim. Remaining censuses that were unchanged are outside this bounded slice.

Candidate debug build completed successfully in 128.85 s. No artifact reader schema bump, no freshness bypass, no source path changes, no release rebuild. Broader source-free compatibility, allocation budget, metadata and package regression tests are still required. The retained release artifacts are unaffected by local code changes.

## Follow-up

Measure candidate byte equality for cold, unchanged, edit/revert and second cold using --check. Verify Ecom exact root freshness after dependency edit/revert with candidate. Check observer-off versus detailed equivalence, tests, and the remaining source-root reversion cases. Do not claim parity of every package or every edit from this single fixture. Release performance qualification remains gated separately.


## Candidate debug byte-parity result

Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/measure-artifact-parity-candidate-20261208-061633/. Candidate debug Archon SHA-256 240b65e893ac337accf08c2494187e655ee5a9fa92f6429f9ea3d5b991774188; Universe unchanged. Five-stage strict driver --check completed with exit 0. Cold, unchanged, reverted and independently cold builds all have identical object digest dfa9acd8984a73efd8e6ada345be0f83a023b34fcf21d39aa965815c2eac7f2f and exact file SHA-256 8189f6b8b88050c06d682c1f647a7b24b6c018be58f52180ada03a2f81e3af8c, identical generation key and every section digest. Edited source generated dbf7dee88fe9ed4bdc4d227d7d0130e8d2d3438aed56860cc1fe68d84c8b9a32, distinct as expected. All five builds successfully admitted their outputs. This verifies the combined patch for the measured Measure fixture, not general cross-package parity or release performance.

## Ecom downstream reversion qualification

All four focused candidate-debug invocations passed. Same executable and Universe as Measure candidate. Measure's exact artifact identity and root generation pointer return to baseline after private dependency body reversion. The restored check has zero package.capture.total spans and one semantic update (Measure incremental rebuild), unlike the edited check with Ecom CheckOnly capture. This verifies the downstream freshness hit without changing the freshness oracle.

| Scenario | Wall ms | Captures | Semantic updates | Body recomputations |
|---|---:|---:|---:|---:|
| D0-build | 41648.17 | 4 | 4 | 1181 |
| D0-check | 6427.35 | 0 | 0 | 0 |
| E2-private-dependency-body | 19368.12 | 1 | 2 | 689 |
| E2-private-dependency-body-restored | 14656.40 | 0 | 1 | 327 |

Raw evidence: ecom-dependency-reversion-candidate-20261208-061804/. Single debug observations; not release timing certification.
