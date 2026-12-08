# Incremental artifact reversion parity

Date: 2026-12-08 | State: IMPLEMENTED / MEASURE FOCUSED DEBUG VERIFIED; broader and release qualification open.
Owner: opt.compile.package-build-scheduling-and-incrementality. No duplicate task created.

Independent Measure cold/edit/revert/cold reproduction using preserved release showed the restored source and generation key produce a different artifact. Only SEMANTIC_WORLD and METADATA differ; executable, interface, query image, module world and attributes match. Typed semantic comparison found six static constants and nine callable analyses differ solely by the order of dependency observations. Metadata comparison found 69 changed root-to-type fingerprint bindings in caller-surface and type-test-target root families; the type fingerprint set is unchanged.

Correction: canonical order by relocated wire identity in callable analysis and static constant dependency exports, restore native ordering after import. Order the two runtime root censuses by portable metadata type fingerprint using a separate scratch exporter before allocating final metadata pool ids. No freshness authority change or reader ABI bump.

Candidate debug executable 240b65e893ac337accf08c2494187e655ee5a9fa92f6429f9ea3d5b991774188 built successfully. Strict five-stage Measure parity driver passed: cold, unchanged, reverted and independent cold artifact SHA-256 8189f6b8b88050c06d682c1f647a7b24b6c018be58f52180ada03a2f81e3af8c. Edited artifact differs as expected. All five outputs independently admitted. Preserved release and Universe unchanged. No new release benchmark.

Analysis: ../../plans/archon-check-performance-qualification/analysis/measure-artifact-reversion-parity.md
Driver: scripts/measure_artifact_parity.py --check
Raw baseline: qualification plan evidence/measure-artifact-parity-20261208-060831/.
Raw candidate: qualification plan evidence/measure-artifact-parity-candidate-20261208-061633/.

## Ecom downstream reversion qualification

All four focused candidate-debug invocations passed. Same executable and Universe as Measure candidate. Measure's exact artifact identity and root generation pointer return to baseline after private dependency body reversion. The restored check has zero package.capture.total spans and one semantic update (Measure incremental rebuild), unlike the edited check with Ecom CheckOnly capture. This verifies the downstream freshness hit without changing the freshness oracle.

| Scenario | Wall ms | Captures | Semantic updates | Body recomputations |
|---|---:|---:|---:|---:|
| D0-build | 41648.17 | 4 | 4 | 1181 |
| D0-check | 6427.35 | 0 | 0 | 0 |
| E2-private-dependency-body | 19368.12 | 1 | 2 | 689 |
| E2-private-dependency-body-restored | 14656.40 | 0 | 1 | 327 |

Raw evidence: ecom-dependency-reversion-candidate-20261208-061804/. Single debug observations; not release timing certification.

Plan-local retrospective implementation record: [ACQ-015](../../plans/archon-check-performance-qualification/tickets/ACQ-015-deterministic-artifact-reversion-parity.md). Global task ownership and original qualification limits unchanged.
