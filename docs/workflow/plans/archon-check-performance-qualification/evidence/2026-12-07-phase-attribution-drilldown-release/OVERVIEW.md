# Archon performance attribution overview

Source directory: /Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-07-phase-attribution-drilldown-release

Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.

## Run overview

| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 6,174.25 | 2,205.59 | 1,332.25 | 1 | 2,752.53 | 940.89 | 1,118.77 |
| cli | state-warm-01 | 5,525.14 | 2,100.91 | 1,226.33 | 1 | 2,439.27 | 830.94 | 1,020.26 |
| ecom | state-cold-01 | 37,109.80 | 2,136.41 | 1,268.08 | 4 | 14,912.66 | 15,894.78 | 3,647.73 |
| ecom | state-warm-01 | 14,446.60 | 2,011.97 | 1,199.65 | 1 | 4,879.65 | 6,176.27 | 1,124.92 |
| measure | state-cold-01 | 8,302.10 | 1,977.71 | 1,179.92 | 1 | 2,925.60 | 3,180.81 | 272.68 |
| measure | state-warm-01 | 8,359.06 | 2,016.37 | 1,224.84 | 1 | 2,947.22 | 3,213.66 | 273.60 |
| weave | state-cold-01 | 22,531.13 | 2,075.17 | 1,239.54 | 2 | 10,741.59 | 8,424.49 | 4,015.79 |
| weave | state-warm-01 | 19,008.77 | 2,031.71 | 1,200.12 | 1 | 8,931.64 | 7,567.20 | 3,233.98 |
| weave-composable-api | state-cold-01 | 26,877.19 | 2,079.47 | 1,280.89 | 1 | 12,410.58 | 12,049.62 | 3,339.57 |
| weave-composable-api | state-warm-01 | 27,092.11 | 2,047.43 | 1,201.73 | 1 | 12,976.69 | 11,750.75 | 3,487.45 |

## Cold / warm comparison

| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | 6,174.25 | 5,525.14 | 0.895x | 1 | 1 | 2,752.53 | 2,439.27 | 940.89 | 830.94 |
| ecom | 37,109.80 | 14,446.60 | 0.389x | 4 | 1 | 14,912.66 | 4,879.65 | 15,894.78 | 6,176.27 |
| measure | 8,302.10 | 8,359.06 | 1.007x | 1 | 1 | 2,925.60 | 2,947.22 | 3,180.81 | 3,213.66 |
| weave | 22,531.13 | 19,008.77 | 0.844x | 2 | 1 | 10,741.59 | 8,931.64 | 8,424.49 | 7,567.20 |
| weave-composable-api | 26,877.19 | 27,092.11 | 1.008x | 1 | 1 | 12,410.58 | 12,976.69 | 12,049.62 | 11,750.75 |

## Incremental graph attribution

Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count.

| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 940.89 | 1,011 | 501.09 | 394.20 | 891.32 | 1,082 | 8 |
| cli | state-warm-01 | 830.94 | 1,011 | 444.69 | 342.62 | 783.08 | 1,082 | 8 |
| ecom | state-cold-01 | 15,894.78 | 8,491 | 9,653.81 | 5,840.12 | 15,426.54 | 6,030 | 11 |
| ecom | state-warm-01 | 6,176.27 | 3,259 | 3,854.28 | 2,310.65 | 6,158.95 | 2,121 | 11 |
| measure | state-cold-01 | 3,180.81 | 1,866 | 1,950.63 | 1,211.24 | 3,156.96 | 1,171 | 6 |
| measure | state-warm-01 | 3,213.66 | 1,866 | 1,940.42 | 1,255.08 | 3,191.12 | 1,171 | 6 |
| weave | state-cold-01 | 8,424.49 | 3,811 | 4,686.65 | 3,264.46 | 7,842.84 | 3,507 | 7 |
| weave | state-warm-01 | 7,567.20 | 2,550 | 4,273.57 | 2,757.55 | 6,901.97 | 2,504 | 7 |
| weave-composable-api | state-cold-01 | 12,049.62 | 3,791 | 6,574.20 | 4,766.68 | 11,166.10 | 3,892 | 7 |
| weave-composable-api | state-warm-01 | 11,750.75 | 3,791 | 6,483.63 | 4,535.23 | 10,852.03 | 3,892 | 7 |

## Top semantic query families

### cli — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 349 | 351 | 0 | 687.09 |
| callable_declaration_contract | 564 | 222 | 347 | 313.04 |
| field_signature | 47 | 47 | 0 | 88.17 |
| generic_conformance | 15 | 37 | 0 | 13.27 |
| declaration_surface | 53 | 53 | 0 | 4.51 |
| effective_witness_route | 14 | 7 | 7 | 3.47 |
| linked_name | 200 | 200 | 0 | 2.57 |
| callable_signature | 177 | 401 | 0 | 2.11 |

### cli — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 349 | 351 | 0 | 626.10 |
| callable_declaration_contract | 564 | 222 | 347 | 285.19 |
| field_signature | 47 | 47 | 0 | 80.63 |
| generic_conformance | 15 | 37 | 0 | 12.95 |
| declaration_surface | 53 | 53 | 0 | 4.04 |
| effective_witness_route | 14 | 7 | 7 | 3.22 |
| linked_name | 200 | 200 | 0 | 2.15 |
| callable_signature | 177 | 401 | 0 | 1.77 |

### ecom — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,394 | 1,869 | 17 | 2,231.81 |
| callable_declaration_contract | 4,427 | 1,734 | 2,826 | 1,016.80 |
| field_signature | 93 | 93 | 0 | 186.09 |
| effective_witness_route | 488 | 244 | 244 | 35.70 |
| static_constant | 125 | 125 | 0 | 34.43 |
| attribute_argument | 89 | 89 | 0 | 28.94 |
| linked_name | 1,829 | 1,829 | 0 | 24.27 |
| declaration_surface | 473 | 473 | 0 | 15.95 |

### ecom — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 370 | 478 | 2 | 659.96 |
| callable_declaration_contract | 1,465 | 680 | 738 | 378.66 |
| attribute_argument | 89 | 89 | 0 | 28.39 |
| linked_name | 1,010 | 1,010 | 0 | 13.00 |
| static_constant | 38 | 38 | 0 | 8.30 |
| module_behavior_route | 616 | 616 | 0 | 5.69 |
| callable_signature | 415 | 990 | 0 | 4.62 |
| generic_conformance | 54 | 56 | 0 | 4.24 |

### measure — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 326 | 609 | 4 | 185.35 |
| static_constant | 87 | 87 | 0 | 25.07 |
| effective_witness_route | 292 | 146 | 146 | 23.53 |
| callable_declaration_contract | 1,126 | 339 | 933 | 16.34 |
| checked_static_body | 2 | 1 | 0 | 5.03 |
| source_formal_attachment | 326 | 326 | 0 | 2.76 |
| callable_definition | 636 | 316 | 320 | 2.52 |
| linked_name | 186 | 186 | 0 | 2.29 |

### measure — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 326 | 609 | 4 | 191.78 |
| static_constant | 87 | 87 | 0 | 27.53 |
| effective_witness_route | 292 | 146 | 146 | 23.28 |
| callable_declaration_contract | 1,126 | 339 | 933 | 8.96 |
| checked_static_body | 2 | 1 | 0 | 5.21 |
| source_formal_attachment | 326 | 326 | 0 | 2.91 |
| linked_name | 186 | 186 | 0 | 2.17 |
| callable_definition | 636 | 316 | 320 | 2.13 |

### weave — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,144 | 1,191 | 15 | 2,451.22 |
| callable_declaration_contract | 2,210 | 806 | 1,344 | 1,169.76 |
| field_signature | 132 | 132 | 0 | 278.00 |
| generic_conformance | 63 | 118 | 0 | 39.63 |
| declaration_surface | 222 | 222 | 0 | 21.07 |
| linked_name | 788 | 788 | 0 | 18.42 |
| callable_signature | 584 | 1,317 | 0 | 9.35 |
| effective_witness_route | 116 | 58 | 58 | 7.56 |

### weave — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 894 | 915 | 15 | 2,140.82 |
| callable_declaration_contract | 1,554 | 531 | 973 | 789.44 |
| field_signature | 106 | 106 | 0 | 221.15 |
| generic_conformance | 56 | 107 | 0 | 31.78 |
| declaration_surface | 135 | 135 | 0 | 15.96 |
| linked_name | 586 | 586 | 0 | 8.62 |
| effective_witness_route | 96 | 48 | 48 | 6.07 |
| callable_signature | 390 | 909 | 0 | 5.63 |

### weave-composable-api — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,460 | 1,514 | 49 | 1,730.16 |
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,209.29 |
| field_signature | 157 | 157 | 0 | 306.04 |
| declaration_surface | 185 | 185 | 0 | 23.02 |
| generic_conformance | 92 | 93 | 0 | 19.03 |
| linked_name | 891 | 891 | 0 | 12.75 |
| callable_signature | 628 | 1,493 | 0 | 9.07 |
| effective_witness_route | 152 | 76 | 76 | 8.90 |

### weave-composable-api — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,460 | 1,514 | 49 | 1,776.14 |
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,306.88 |
| field_signature | 157 | 157 | 0 | 313.87 |
| declaration_surface | 185 | 185 | 0 | 26.15 |
| linked_name | 891 | 891 | 0 | 13.82 |
| generic_conformance | 92 | 93 | 0 | 10.03 |
| callable_signature | 628 | 1,493 | 0 | 9.68 |
| effective_witness_route | 152 | 76 | 76 | 9.45 |
