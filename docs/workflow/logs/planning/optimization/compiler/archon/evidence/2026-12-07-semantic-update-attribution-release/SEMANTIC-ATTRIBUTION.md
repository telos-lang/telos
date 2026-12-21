# Semantic-update attribution

Dataset: 2026-12-07-semantic-update-attribution-release

One detailed state-cold and one detailed state-warm fresh-process sample were recorded for cli, measure, and weave-composable-api with semantic-update child spans enabled. Values are diagnostic attribution, not final statistical qualification.

## Coverage

| Package | State | Semantic total | Child-span union | Coverage | Residual |
|---|---|---:|---:|---:|---:|
| cli | state-cold-01 | 2,798.197 ms | 2,795.665 ms | 99.91% | 2.531 ms |
| cli | state-warm-01 | 2,988.599 ms | 2,985.952 ms | 99.91% | 2.647 ms |
| measure | state-cold-01 | 3,107.141 ms | 3,101.716 ms | 99.83% | 5.425 ms |
| measure | state-warm-01 | 2,984.864 ms | 2,979.239 ms | 99.81% | 5.625 ms |
| weave-composable-api | state-cold-01 | 12,244.104 ms | 12,232.731 ms | 99.91% | 11.373 ms |
| weave-composable-api | state-warm-01 | 12,097.931 ms | 12,085.796 ms | 99.90% | 12.135 ms |

## Dominant semantic-update phases

### cli — state-cold-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,459.637 | 52.16% |
| semantic.update.callable_bodies.initial | 676.908 | 24.19% |
| semantic.update.callable_signatures | 459.202 | 16.41% |
| semantic.update.source_index | 84.825 | 3.03% |
| semantic.update.conformances | 50.051 | 1.79% |
| semantic.update.snapshot_publication | 21.315 | 0.76% |

### cli — state-warm-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,561.913 | 52.26% |
| semantic.update.callable_bodies.initial | 702.322 | 23.50% |
| semantic.update.callable_signatures | 521.832 | 17.46% |
| semantic.update.source_index | 83.654 | 2.80% |
| semantic.update.conformances | 50.973 | 1.71% |
| semantic.update.snapshot_publication | 20.695 | 0.69% |

### measure — state-cold-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,749.644 | 56.31% |
| semantic.update.callable_bodies.initial | 489.007 | 15.74% |
| semantic.update.conformances | 417.974 | 13.45% |
| semantic.update.static_definitions | 184.842 | 5.95% |
| semantic.update.source_index | 92.996 | 2.99% |
| semantic.update.callable_signatures | 78.570 | 2.53% |

### measure — state-warm-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 1,719.206 | 57.60% |
| semantic.update.callable_bodies.initial | 431.679 | 14.46% |
| semantic.update.conformances | 386.498 | 12.95% |
| semantic.update.static_definitions | 198.107 | 6.64% |
| semantic.update.source_index | 92.346 | 3.09% |
| semantic.update.callable_signatures | 71.068 | 2.38% |

### weave-composable-api — state-cold-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 6,437.001 | 52.57% |
| semantic.update.callable_bodies.initial | 3,244.957 | 26.50% |
| semantic.update.callable_signatures | 1,781.724 | 14.55% |
| semantic.update.source_index | 307.182 | 2.51% |
| semantic.update.conformances | 260.237 | 2.13% |
| semantic.update.snapshot_publication | 82.835 | 0.68% |

### weave-composable-api — state-warm-01

| Phase | Inclusive ms | Share of semantic total |
|---|---:|---:|
| semantic.update.module_bodies | 6,358.173 | 52.56% |
| semantic.update.callable_bodies.initial | 3,188.463 | 26.36% |
| semantic.update.callable_signatures | 1,764.836 | 14.59% |
| semantic.update.source_index | 309.340 | 2.56% |
| semantic.update.conformances | 253.424 | 2.09% |
| semantic.update.snapshot_publication | 87.632 | 0.72% |

## Complete phase matrix

| Package | State | advisory | callable_bodies.initial | callable_signatures | conformances | declaration_surfaces | declarations | dependency_graphs | effects | formal_projection | generic_headers | inputs | invalidation | module_bodies | snapshot_publication | source_index | static_definitions | structural_shards |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 0.069 | 676.908 | 459.202 | 50.051 | 18.525 | 1.876 | 1.902 | 0.451 | 13.834 | 1.404 | 0.228 | 0.106 | 1,459.637 | 21.315 | 84.825 | 3.868 | 1.462 |
| cli | state-warm-01 | 0.035 | 702.322 | 521.832 | 50.973 | 19.714 | 1.807 | 1.671 | 0.404 | 14.221 | 1.270 | 0.169 | 0.018 | 1,561.913 | 20.695 | 83.654 | 4.081 | 1.172 |
| measure | state-cold-01 | 0.052 | 489.007 | 78.570 | 417.974 | 44.323 | 2.937 | 4.350 | 0.838 | 10.856 | 1.252 | 0.297 | 0.031 | 1,749.644 | 21.532 | 92.996 | 184.842 | 2.216 |
| measure | state-warm-01 | 0.066 | 431.679 | 71.068 | 386.498 | 37.991 | 2.470 | 3.741 | 0.794 | 10.602 | 1.098 | 0.294 | 0.029 | 1,719.206 | 21.153 | 92.346 | 198.107 | 2.096 |
| weave-composable-api | state-cold-01 | 0.178 | 3,244.957 | 1,781.724 | 260.237 | 29.002 | 6.073 | 6.835 | 2.355 | 47.795 | 2.147 | 0.799 | 0.058 | 6,437.001 | 82.835 | 307.182 | 17.989 | 5.564 |
| weave-composable-api | state-warm-01 | 0.159 | 3,188.463 | 1,764.836 | 253.424 | 28.458 | 6.127 | 6.961 | 2.177 | 52.242 | 2.140 | 0.828 | 0.042 | 6,358.173 | 87.632 | 309.340 | 19.501 | 5.294 |

## Interpretation

- Child coverage uses the union of direct-child intervals of semantic.update.total, not a naive sum.
- semantic.update.module_bodies is the dominant semantic owner across these representative workloads.
- callable-bodies and callable-signature work are the next large owners for source-heavy workloads; measure additionally exposes material conformance work.
- Query recomputation timings remain diagnostic provider attribution and can overlap nested or re-entrant work; they must not be added to phase wall time.
- This dataset is sufficient for semantic phase ownership, but not for statistical qualification of optimization speedups.
