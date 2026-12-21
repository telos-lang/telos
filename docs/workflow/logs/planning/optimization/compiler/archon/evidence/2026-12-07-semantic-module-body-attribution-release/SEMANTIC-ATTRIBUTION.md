# Semantic-update attribution

Dataset: 2026-12-07-semantic-module-body-attribution-release

One detailed state-cold and one detailed state-warm fresh-process sample were recorded for cli, measure, and weave-composable-api with semantic-update child spans enabled. Values are diagnostic attribution, not final statistical qualification.

## Coverage

| Package | State | Semantic total | Child-span union | Coverage | Residual |
|---|---|---:|---:|---:|---:|
| cli | state-cold-01 | 2,644.403 ms | 2,641.462 ms | 99.89% | 2.940 ms |
| cli | state-warm-01 | 2,554.559 ms | 2,551.775 ms | 99.89% | 2.784 ms |
| measure | state-cold-01 | 3,015.395 ms | 3,009.937 ms | 99.82% | 5.458 ms |
| measure | state-warm-01 | 3,230.611 ms | 3,225.052 ms | 99.83% | 5.559 ms |
| weave-composable-api | state-cold-01 | 11,768.639 ms | 11,758.158 ms | 99.91% | 10.482 ms |
| weave-composable-api | state-warm-01 | 11,828.496 ms | 11,817.186 ms | 99.90% | 11.310 ms |

## Dominant semantic-update phases

### cli — state-cold-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,350.134 | 51.06% |
| semantic.update.callable_bodies.initial | 679.861 | 25.71% |
| semantic.update.callable_signatures | 418.748 | 15.84% |
| semantic.update.source_index | 80.841 | 3.06% |
| semantic.update.conformances | 48.465 | 1.83% |
| semantic.update.snapshot_publication | 20.461 | 0.77% |

### cli — state-warm-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,279.016 | 50.07% |
| semantic.update.callable_bodies.initial | 636.647 | 24.92% |
| semantic.update.callable_signatures | 446.781 | 17.49% |
| semantic.update.source_index | 80.509 | 3.15% |
| semantic.update.conformances | 47.243 | 1.85% |
| semantic.update.snapshot_publication | 19.687 | 0.77% |

### measure — state-cold-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,757.015 | 58.27% |
| semantic.update.callable_bodies.initial | 438.269 | 14.53% |
| semantic.update.conformances | 380.670 | 12.62% |
| semantic.update.static_definitions | 191.622 | 6.35% |
| semantic.update.source_index | 90.909 | 3.01% |
| semantic.update.callable_signatures | 71.004 | 2.35% |

### measure — state-warm-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,904.940 | 58.97% |
| semantic.update.callable_bodies.initial | 471.122 | 14.58% |
| semantic.update.conformances | 392.397 | 12.15% |
| semantic.update.static_definitions | 201.929 | 6.25% |
| semantic.update.source_index | 97.400 | 3.01% |
| semantic.update.callable_signatures | 75.135 | 2.33% |

### weave-composable-api — state-cold-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 6,004.178 | 51.02% |
| semantic.update.callable_bodies.initial | 3,204.829 | 27.23% |
| semantic.update.callable_signatures | 1,803.744 | 15.33% |
| semantic.update.source_index | 290.018 | 2.46% |
| semantic.update.conformances | 263.903 | 2.24% |
| semantic.update.snapshot_publication | 76.502 | 0.65% |

### weave-composable-api — state-warm-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 6,263.731 | 52.95% |
| semantic.update.callable_bodies.initial | 3,112.782 | 26.32% |
| semantic.update.callable_signatures | 1,695.000 | 14.33% |
| semantic.update.source_index | 298.264 | 2.52% |
| semantic.update.conformances | 248.900 | 2.10% |
| semantic.update.snapshot_publication | 79.723 | 0.67% |

## Complete phase matrix

| Package | State | advisory | callable_bodies.initial | callable_signatures | conformances | declaration_surfaces | declarations | dependency_graphs | effects | formal_projection | generic_headers | inputs | invalidation | module_bodies | snapshot_publication | source_index | static_definitions | structural_shards |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 0.075 | 679.861 | 418.748 | 48.465 | 17.712 | 2.044 | 2.201 | 0.506 | 13.268 | 1.501 | 0.240 | 0.108 | 1,350.134 | 20.461 | 80.841 | 3.790 | 1.508 |
| cli | state-warm-01 | 0.034 | 636.647 | 446.781 | 47.243 | 17.717 | 2.037 | 1.663 | 0.468 | 13.378 | 1.313 | 0.159 | 0.022 | 1,279.016 | 19.687 | 80.509 | 3.908 | 1.196 |
| measure | state-cold-01 | 0.055 | 438.269 | 71.004 | 380.670 | 36.753 | 2.442 | 3.671 | 0.779 | 10.830 | 1.076 | 0.287 | 0.031 | 1,757.015 | 22.204 | 90.909 | 191.622 | 2.318 |
| measure | state-warm-01 | 0.060 | 471.122 | 75.135 | 392.397 | 38.706 | 2.474 | 3.696 | 1.265 | 10.958 | 1.441 | 0.289 | 0.030 | 1,904.940 | 21.118 | 97.400 | 201.929 | 2.093 |
| weave-composable-api | state-cold-01 | 0.159 | 3,204.829 | 1,803.744 | 263.903 | 28.286 | 6.203 | 6.636 | 1.927 | 46.384 | 2.241 | 0.788 | 0.049 | 6,004.178 | 76.502 | 290.018 | 16.654 | 5.659 |
| weave-composable-api | state-warm-01 | 0.163 | 3,112.782 | 1,695.000 | 248.900 | 29.606 | 6.029 | 6.723 | 2.303 | 47.631 | 2.272 | 0.861 | 0.047 | 6,263.731 | 79.723 | 298.264 | 17.551 | 5.600 |

## Interpretation

- Child coverage uses the union of direct-child intervals of semantic.update.total, not a naive sum.
- semantic.update.module_bodies is the dominant semantic owner across these representative workloads.
- callable-bodies and callable-signature work are the next large owners for source-heavy workloads; measure additionally exposes material conformance work.
- Query recomputation timings remain diagnostic provider attribution and can overlap nested or re-entrant work; they must not be added to phase wall time.
- This dataset is sufficient for semantic phase ownership, but not for statistical qualification of optimization speedups.
