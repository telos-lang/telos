# Ecom preserved-release state matrix — 2026-12-08

Preserved executable SHA-256: ad0f471f039532715f0dca34368423f9256013749e2795ca4f4c12257961cbfa. Universe: 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8. Source HEAD: 89fa9338f45d5be29527602568db8453853e3abb plus pre-existing dirty worktree. These are pre-T0154 release observations, not release certification of the candidate. Fresh processes and temporary package-local state; one observation per scenario. Timings include detailed observability. No release rebuild.

## Cold/warm and freshness

| Scenario | Wall ms | Exit | Capture | Semantic update | Graph | Callable bodies recomputed |
|---|---:|---:|---:|---:|---:|---:|
| C0-cold | 19217.47 | 0 | 4 | 4 | 3 | 1181 |
| C1-testkit-only | 16081.16 | 0 | 3 | 3 | 2 | 1020 |
| C2-dependencies-ready | 3764.22 | 0 | 1 | 1 | 0 | 362 |
| W0-check-after-check | 3785.75 | 0 | 1 | 1 | 0 | 362 |
| W1-build | 11812.38 | 0 | 1 | 1 | 1 | 362 |
| W1-check-after-build | 2704.07 | 0 | 0 | 0 | 0 | 0 |
| E1-root-body-edit | 3755.77 | 0 | 1 | 1 | 0 | 362 |
| E1-restored | 2959.34 | 0 | 0 | 0 | 0 | 0 |
| H1-corrupt-root-object | 3883.52 | 0 | 1 | 1 | 0 | 362 |
| H1-restored | 2722.42 | 0 | 0 | 0 | 0 | 0 |

## Dependency edits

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

All 18 invocations passed. Check-only never publishes root authority; valid build artifact skips semantic capture, edits/corruption trigger checking. Measure's restored source generation key matches the original, but the artifact digest changes. Exact root freshness therefore remains a miss; investigate artifact section parity separately. E4 revert is confounded by the prior Measure artifact change. Full provider-locality and release regression qualification remain open.

See [critical-path analysis](../../../../plans/archon-check-performance-qualification/analysis/ecom-check-critical-path.md) and raw evidence directories `ecom-state-matrix-20261208-021434`, `ecom-dependency-edits-20261208-021719` under the qualification plan.
