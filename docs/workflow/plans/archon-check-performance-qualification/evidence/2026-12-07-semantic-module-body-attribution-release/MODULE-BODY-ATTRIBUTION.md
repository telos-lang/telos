# Semantic module-body attribution

Dataset: 2026-12-07-semantic-module-body-attribution-release

One detailed state-cold and one detailed state-warm fresh-process sample were recorded for cli, measure, and weave-composable-api using the final nested semantic module-body instrumentation.

## Coverage

| Package | State | Semantic total | Semantic direct-child coverage | Semantic residual | Module-bodies total | Module child coverage | Module residual |
|---|---|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 2,644.403 ms | 99.89% | 2.940 ms | 1,350.134 ms | 100.00% | 0.002 ms |
| cli | state-warm-01 | 2,554.559 ms | 99.89% | 2.784 ms | 1,279.016 ms | 100.00% | 0.004 ms |
| measure | state-cold-01 | 3,015.395 ms | 99.82% | 5.458 ms | 1,757.015 ms | 100.00% | 0.002 ms |
| measure | state-warm-01 | 3,230.611 ms | 99.83% | 5.559 ms | 1,904.940 ms | 100.00% | 0.002 ms |
| weave-composable-api | state-cold-01 | 11,768.639 ms | 99.91% | 10.482 ms | 6,004.178 ms | 100.00% | 0.002 ms |
| weave-composable-api | state-warm-01 | 11,828.496 ms | 99.90% | 11.310 ms | 6,263.731 ms | 100.00% | 0.002 ms |

## Module-body subphases

| Package | State | Module bindings | Module initializers | Downstream callable bodies | Diagnostics | Publication prep |
|---|---|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 0.180 ms | 0.267 ms | 1,348.047 ms | 1.111 ms | 0.526 ms |
| cli | state-warm-01 | 0.163 ms | 0.261 ms | 1,277.107 ms | 0.960 ms | 0.522 ms |
| measure | state-cold-01 | 0.897 ms | 19.986 ms | 1,733.301 ms | 1.793 ms | 1.036 ms |
| measure | state-warm-01 | 0.895 ms | 21.646 ms | 1,878.926 ms | 2.229 ms | 1.241 ms |
| weave-composable-api | state-cold-01 | 0.598 ms | 1.602 ms | 5,994.947 ms | 4.595 ms | 2.434 ms |
| weave-composable-api | state-warm-01 | 0.616 ms | 1.209 ms | 6,254.025 ms | 5.034 ms | 2.845 ms |

## Dominant ownership

### cli — state-cold-01

| Subphase | Inclusive ms | Share of module-bodies | Share of semantic total |
|---|---:|---:|---:|
| semantic.update.callable_bodies.downstream | 1,348.047 | 99.85% | 50.98% |
| semantic.update.diagnostics | 1.111 | 0.08% | 0.04% |
| semantic.update.module_publication_prep | 0.526 | 0.04% | 0.02% |
| semantic.update.module_initializers | 0.267 | 0.02% | 0.01% |
| semantic.update.module_bindings | 0.180 | 0.01% | 0.01% |

### cli — state-warm-01

| Subphase | Inclusive ms | Share of module-bodies | Share of semantic total |
|---|---:|---:|---:|
| semantic.update.callable_bodies.downstream | 1,277.107 | 99.85% | 49.99% |
| semantic.update.diagnostics | 0.960 | 0.08% | 0.04% |
| semantic.update.module_publication_prep | 0.522 | 0.04% | 0.02% |
| semantic.update.module_initializers | 0.261 | 0.02% | 0.01% |
| semantic.update.module_bindings | 0.163 | 0.01% | 0.01% |

### measure — state-cold-01

| Subphase | Inclusive ms | Share of module-bodies | Share of semantic total |
|---|---:|---:|---:|
| semantic.update.callable_bodies.downstream | 1,733.301 | 98.65% | 57.48% |
| semantic.update.module_initializers | 19.986 | 1.14% | 0.66% |
| semantic.update.diagnostics | 1.793 | 0.10% | 0.06% |
| semantic.update.module_publication_prep | 1.036 | 0.06% | 0.03% |
| semantic.update.module_bindings | 0.897 | 0.05% | 0.03% |

### measure — state-warm-01

| Subphase | Inclusive ms | Share of module-bodies | Share of semantic total |
|---|---:|---:|---:|
| semantic.update.callable_bodies.downstream | 1,878.926 | 98.63% | 58.16% |
| semantic.update.module_initializers | 21.646 | 1.14% | 0.67% |
| semantic.update.diagnostics | 2.229 | 0.12% | 0.07% |
| semantic.update.module_publication_prep | 1.241 | 0.07% | 0.04% |
| semantic.update.module_bindings | 0.895 | 0.05% | 0.03% |

### weave-composable-api — state-cold-01

| Subphase | Inclusive ms | Share of module-bodies | Share of semantic total |
|---|---:|---:|---:|
| semantic.update.callable_bodies.downstream | 5,994.947 | 99.85% | 50.94% |
| semantic.update.diagnostics | 4.595 | 0.08% | 0.04% |
| semantic.update.module_publication_prep | 2.434 | 0.04% | 0.02% |
| semantic.update.module_initializers | 1.602 | 0.03% | 0.01% |
| semantic.update.module_bindings | 0.598 | 0.01% | 0.01% |

### weave-composable-api — state-warm-01

| Subphase | Inclusive ms | Share of module-bodies | Share of semantic total |
|---|---:|---:|---:|
| semantic.update.callable_bodies.downstream | 6,254.025 | 99.85% | 52.87% |
| semantic.update.diagnostics | 5.034 | 0.08% | 0.04% |
| semantic.update.module_publication_prep | 2.845 | 0.05% | 0.02% |
| semantic.update.module_initializers | 1.209 | 0.02% | 0.01% |
| semantic.update.module_bindings | 0.616 | 0.01% | 0.01% |

## Interpretation

- Semantic direct-child coverage remains above 99% across every focused sample.
- The nested module-body children explain the large module_bodies bucket; the residual is reported explicitly above and is the criterion for closing phase ownership.
- Module initializer checking and downstream callable-body convergence are separate measured owners rather than one opaque semantic bucket.
- These detailed single samples are attribution evidence only; observer-off matched repetitions remain required to certify speedups.
