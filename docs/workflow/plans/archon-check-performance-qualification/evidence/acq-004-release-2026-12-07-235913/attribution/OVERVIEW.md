# Archon performance attribution overview

Source directory: /Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/archon-check-performance-qualification/evidence/acq-004-release-2026-12-07-235913/attribution

Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.

## Run overview

| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 3,609.47 | 2,006.28 | 1,171.83 | 1 | 1,320.43 | 0.00 | 1,099.70 |
| cli | state-warm-01 | 3,381.63 | 1,970.56 | 1,176.22 | 1 | 1,282.06 | 0.00 | 1,061.77 |
| ecom | state-cold-01 | 21,810.02 | 2,251.37 | 1,185.97 | 4 | 5,938.78 | 8,882.89 | 2,789.41 |
| ecom | state-warm-01 | 5,177.77 | 2,058.95 | 1,207.68 | 1 | 1,735.59 | 0.00 | 974.17 |
| measure | state-cold-01 | 3,371.44 | 2,083.05 | 1,270.13 | 1 | 1,096.33 | 0.00 | 117.73 |
| measure | state-warm-01 | 3,279.15 | 2,028.16 | 1,204.13 | 1 | 1,088.58 | 0.00 | 115.30 |
| weave-composable-api | state-cold-01 | 6,132.46 | 2,058.09 | 1,261.65 | 1 | 3,741.56 | 0.00 | 2,648.64 |
| weave-composable-api | state-warm-01 | 6,533.14 | 2,284.20 | 1,318.32 | 1 | 3,940.02 | 0.00 | 2,731.99 |

## Cold / warm comparison

| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | 3,609.47 | 3,381.63 | 0.937x | 1 | 1 | 1,320.43 | 1,282.06 | 0.00 | 0.00 |
| ecom | 21,810.02 | 5,177.77 | 0.237x | 4 | 1 | 5,938.78 | 1,735.59 | 8,882.89 | 0.00 |
| measure | 3,371.44 | 3,279.15 | 0.973x | 1 | 1 | 1,096.33 | 1,088.58 | 0.00 | 0.00 |
| weave-composable-api | 6,132.46 | 6,533.14 | 1.065x | 1 | 1 | 3,741.56 | 3,940.02 | 0.00 | 0.00 |

## Semantic update stage attribution

These rows partition the coarse semantic update stages. Nested module-body child phases are excluded here and reported separately below.

| Package | State | Semantic total ms | Module bodies ms | Initial bodies ms | Signatures ms | Conformances ms | Static ms | Source index ms | Other stages ms | Unattributed ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 1,320.43 | 8.27 | 717.21 | 490.36 | 52.31 | 3.75 | 0.28 | 45.17 | 3.08 | 99.77% |
| cli | state-warm-01 | 1,282.06 | 11.30 | 647.38 | 524.49 | 47.40 | 3.95 | 0.25 | 44.61 | 2.68 | 99.79% |
| ecom | state-cold-01 | 5,938.78 | 238.63 | 2,155.22 | 1,544.26 | 870.19 | 320.80 | 403.49 | 371.68 | 34.50 | 99.42% |
| ecom | state-warm-01 | 1,735.59 | 127.86 | 679.40 | 516.20 | 190.89 | 109.59 | 0.42 | 102.63 | 8.59 | 99.50% |
| measure | state-cold-01 | 1,096.33 | 73.75 | 276.87 | 73.00 | 396.57 | 199.28 | 0.43 | 70.80 | 5.63 | 99.49% |
| measure | state-warm-01 | 1,088.58 | 73.93 | 265.59 | 74.14 | 401.57 | 197.33 | 0.42 | 69.33 | 6.27 | 99.42% |
| weave-composable-api | state-cold-01 | 3,741.56 | 47.67 | 1,342.79 | 1,914.55 | 261.36 | 19.76 | 0.97 | 143.11 | 11.35 | 99.70% |
| weave-composable-api | state-warm-01 | 3,940.02 | 47.91 | 1,477.73 | 1,885.08 | 362.17 | 19.82 | 0.84 | 134.55 | 11.93 | 99.70% |

## Module-body drill-down

These child spans are nested inside semantic.update.module_bodies; do not add them to the parent duration.

| Package | State | Module bodies ms | Bindings ms | Initializers ms | Downstream bodies ms | Diagnostics ms | Publication prep ms | Residual ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 8.27 | 0.07 | 0.31 | 6.46 | 0.94 | 0.48 | 0.00 | 99.98% |
| cli | state-warm-01 | 11.30 | 0.09 | 0.33 | 8.89 | 1.46 | 0.53 | 0.00 | 99.99% |
| ecom | state-cold-01 | 238.63 | 1.98 | 36.76 | 186.02 | 8.97 | 4.89 | 0.01 | 100.00% |
| ecom | state-warm-01 | 127.86 | 0.62 | 9.88 | 111.50 | 3.73 | 2.14 | 0.00 | 100.00% |
| measure | state-cold-01 | 73.75 | 0.87 | 21.37 | 48.46 | 1.87 | 1.18 | 0.00 | 100.00% |
| measure | state-warm-01 | 73.93 | 0.92 | 21.16 | 48.90 | 1.85 | 1.09 | 0.00 | 100.00% |
| weave-composable-api | state-cold-01 | 47.67 | 0.30 | 1.50 | 38.31 | 4.96 | 2.60 | 0.00 | 99.99% |
| weave-composable-api | state-warm-01 | 47.91 | 0.34 | 1.69 | 38.05 | 5.33 | 2.50 | 0.00 | 100.00% |

## Incremental graph attribution

Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count. Node-capture timing encloses stable-key plus dependency conversion; stable-key sample count can exceed persisted-node count when a candidate is rejected after its primary key is converted.

| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 8,882.89 | 5,232 | 5,263.08 | 3,314.46 | 8,531.37 | 3,909 | 10 |

## Top semantic query families

### cli — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 253 | 255 | 0 | 645.99 |
| callable_declaration_contract | 564 | 222 | 347 | 329.46 |
| field_signature | 47 | 47 | 0 | 94.14 |
| generic_conformance | 15 | 37 | 0 | 14.24 |
| declaration_surface | 53 | 53 | 0 | 4.75 |
| effective_witness_route | 14 | 7 | 7 | 3.21 |
| linked_name | 200 | 200 | 0 | 2.73 |
| callable_signature | 177 | 401 | 0 | 2.25 |

### cli — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 253 | 255 | 0 | 581.67 |
| callable_declaration_contract | 564 | 222 | 347 | 349.83 |
| field_signature | 47 | 47 | 0 | 102.11 |
| generic_conformance | 15 | 37 | 0 | 12.99 |
| declaration_surface | 53 | 53 | 0 | 4.76 |
| effective_witness_route | 14 | 7 | 7 | 3.07 |
| linked_name | 200 | 200 | 0 | 2.44 |
| callable_signature | 177 | 401 | 0 | 2.26 |

### ecom — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 720 | 1,181 | 32 | 1,361.67 |
| callable_declaration_contract | 4,427 | 1,734 | 2,826 | 1,028.08 |
| field_signature | 93 | 93 | 0 | 182.87 |
| effective_witness_route | 488 | 244 | 244 | 40.97 |
| static_constant | 125 | 125 | 0 | 36.36 |
| attribute_argument | 89 | 89 | 0 | 29.05 |
| linked_name | 1,819 | 1,819 | 0 | 22.53 |
| declaration_surface | 473 | 473 | 0 | 15.06 |

### ecom — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 269 | 362 | 17 | 473.55 |
| callable_declaration_contract | 1,465 | 680 | 738 | 419.39 |
| attribute_argument | 89 | 89 | 0 | 28.47 |
| linked_name | 1,008 | 1,008 | 0 | 11.65 |
| static_constant | 38 | 38 | 0 | 7.99 |
| callable_signature | 415 | 989 | 0 | 5.07 |
| module_behavior_route | 612 | 612 | 0 | 5.02 |
| effective_witness_route | 66 | 33 | 33 | 4.50 |

### measure — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 75 | 358 | 4 | 40.18 |
| static_constant | 87 | 87 | 0 | 26.58 |
| effective_witness_route | 292 | 146 | 146 | 23.03 |
| callable_declaration_contract | 1,126 | 339 | 933 | 7.94 |
| checked_static_body | 2 | 1 | 0 | 5.56 |
| callable_definition | 385 | 316 | 69 | 2.41 |
| linked_name | 178 | 178 | 0 | 2.24 |
| callable_signature | 145 | 669 | 0 | 1.72 |

### measure — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 75 | 358 | 4 | 38.23 |
| static_constant | 87 | 87 | 0 | 27.54 |
| effective_witness_route | 292 | 146 | 146 | 22.37 |
| callable_declaration_contract | 1,126 | 339 | 933 | 8.00 |
| checked_static_body | 2 | 1 | 0 | 5.26 |
| callable_definition | 385 | 316 | 69 | 2.34 |
| linked_name | 178 | 178 | 0 | 2.02 |
| callable_signature | 145 | 669 | 0 | 1.63 |

### weave-composable-api — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,324.41 |
| callable_body | 887 | 907 | 83 | 904.90 |
| field_signature | 157 | 157 | 0 | 332.31 |
| declaration_surface | 185 | 185 | 0 | 25.94 |
| linked_name | 891 | 891 | 0 | 14.06 |
| callable_signature | 628 | 1,493 | 0 | 10.77 |
| effective_witness_route | 152 | 76 | 76 | 9.30 |
| generic_conformance | 92 | 93 | 0 | 8.62 |

### weave-composable-api — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,327.43 |
| callable_body | 887 | 907 | 83 | 1,004.77 |
| field_signature | 157 | 157 | 0 | 315.23 |
| declaration_surface | 185 | 185 | 0 | 25.71 |
| linked_name | 891 | 891 | 0 | 14.61 |
| effective_witness_route | 152 | 76 | 76 | 10.55 |
| callable_signature | 628 | 1,493 | 0 | 10.07 |
| generic_conformance | 92 | 93 | 0 | 9.88 |
