# Archon performance attribution overview

Source directory: /Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-07-phase-attribution-release-v2

Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.

## Run overview

| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 6,284.60 | 2,377.41 | 1,474.10 | 1 | 2,819.22 | 864.04 | 1,174.29 |
| cli | state-warm-01 | 6,173.14 | 2,230.93 | 1,373.98 | 1 | 2,660.45 | 1,123.08 | 1,100.28 |
| ecom | state-cold-01 | 34,079.20 | 2,066.68 | 1,241.39 | 4 | 13,817.59 | 14,110.63 | 3,399.35 |
| ecom | state-warm-01 | 14,075.58 | 2,046.86 | 1,205.11 | 1 | 5,261.94 | 5,408.97 | 1,204.01 |
| measure | state-cold-01 | 8,717.32 | 2,234.30 | 1,245.69 | 1 | 2,980.32 | 3,295.08 | 273.41 |
| measure | state-warm-01 | 9,840.43 | 2,543.05 | 1,605.69 | 1 | 3,179.82 | 3,934.79 | 292.95 |
| weave | state-cold-01 | 19,921.17 | 2,055.30 | 1,216.72 | 2 | 9,409.70 | 7,302.06 | 3,413.33 |
| weave | state-warm-01 | 17,375.99 | 1,997.50 | 1,206.79 | 1 | 8,415.21 | 6,526.29 | 2,992.44 |
| weave-composable-api | state-cold-01 | 28,242.17 | 2,065.33 | 1,250.27 | 1 | 12,945.69 | 12,888.48 | 3,466.73 |
| weave-composable-api | state-warm-01 | 26,819.65 | 2,050.88 | 1,229.34 | 1 | 12,101.80 | 12,371.88 | 3,387.04 |

## Cold / warm comparison

| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | 6,284.60 | 6,173.14 | 0.982x | 1 | 1 | 2,819.22 | 2,660.45 | 864.04 | 1,123.08 |
| ecom | 34,079.20 | 14,075.58 | 0.413x | 4 | 1 | 13,817.59 | 5,261.94 | 14,110.63 | 5,408.97 |
| measure | 8,717.32 | 9,840.43 | 1.129x | 1 | 1 | 2,980.32 | 3,179.82 | 3,295.08 | 3,934.79 |
| weave | 19,921.17 | 17,375.99 | 0.872x | 2 | 1 | 9,409.70 | 8,415.21 | 7,302.06 | 6,526.29 |
| weave-composable-api | 28,242.17 | 26,819.65 | 0.950x | 1 | 1 | 12,945.69 | 12,101.80 | 12,888.48 | 12,371.88 |

## Incremental graph attribution

Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count. Node-capture timing encloses stable-key plus dependency conversion; stable-key sample count can exceed persisted-node count when a candidate is rejected after its primary key is converted.

| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 864.04 | 1,011 | 460.51 | 356.64 | 810.68 | 1,082 | 8 |
| cli | state-warm-01 | 1,123.08 | 1,011 | 594.51 | 470.06 | 1,058.74 | 1,082 | 8 |
| ecom | state-cold-01 | 14,110.63 | 8,491 | 8,505.69 | 5,304.98 | 13,759.91 | 6,030 | 11 |
| ecom | state-warm-01 | 5,408.97 | 3,259 | 3,377.03 | 2,020.82 | 5,392.76 | 2,121 | 11 |
| measure | state-cold-01 | 3,295.08 | 1,866 | 2,016.58 | 1,258.78 | 3,271.16 | 1,171 | 6 |
| measure | state-warm-01 | 3,934.79 | 1,866 | 2,349.60 | 1,565.02 | 3,909.14 | 1,171 | 6 |
| weave | state-cold-01 | 7,302.06 | 3,811 | 4,113.89 | 2,743.88 | 6,756.33 | 3,507 | 7 |
| weave | state-warm-01 | 6,526.29 | 2,550 | 3,681.92 | 2,444.51 | 6,029.22 | 2,504 | 7 |
| weave-composable-api | state-cold-01 | 12,888.48 | 3,791 | 7,091.91 | 4,973.60 | 11,876.76 | 3,892 | 7 |
| weave-composable-api | state-warm-01 | 12,371.88 | 3,791 | 6,818.24 | 4,854.65 | 11,512.61 | 3,892 | 7 |

## Top semantic query families

### cli — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 349 | 351 | 0 | 722.41 |
| callable_declaration_contract | 564 | 222 | 347 | 327.14 |
| field_signature | 47 | 47 | 0 | 92.56 |
| generic_conformance | 15 | 37 | 0 | 14.66 |
| declaration_surface | 53 | 53 | 0 | 4.64 |
| effective_witness_route | 14 | 7 | 7 | 3.26 |
| linked_name | 200 | 200 | 0 | 2.74 |
| callable_signature | 177 | 401 | 0 | 2.26 |

### cli — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 349 | 351 | 0 | 675.01 |
| callable_declaration_contract | 564 | 222 | 347 | 308.88 |
| field_signature | 47 | 47 | 0 | 86.52 |
| generic_conformance | 15 | 37 | 0 | 13.54 |
| declaration_surface | 53 | 53 | 0 | 4.47 |
| effective_witness_route | 14 | 7 | 7 | 3.12 |
| linked_name | 200 | 200 | 0 | 2.40 |
| callable_signature | 177 | 401 | 0 | 2.05 |

### ecom — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,394 | 1,869 | 17 | 2,050.64 |
| callable_declaration_contract | 4,427 | 1,734 | 2,826 | 974.02 |
| field_signature | 93 | 93 | 0 | 169.76 |
| effective_witness_route | 488 | 244 | 244 | 35.28 |
| static_constant | 125 | 125 | 0 | 33.86 |
| attribute_argument | 89 | 89 | 0 | 29.58 |
| linked_name | 1,829 | 1,829 | 0 | 21.69 |
| declaration_surface | 473 | 473 | 0 | 13.68 |

### ecom — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 370 | 478 | 2 | 714.83 |
| callable_declaration_contract | 1,465 | 680 | 738 | 400.43 |
| attribute_argument | 89 | 89 | 0 | 30.45 |
| linked_name | 1,010 | 1,010 | 0 | 12.81 |
| static_constant | 38 | 38 | 0 | 8.54 |
| module_behavior_route | 616 | 616 | 0 | 5.81 |
| callable_signature | 415 | 990 | 0 | 4.96 |
| generic_conformance | 54 | 56 | 0 | 4.16 |

### measure — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 326 | 609 | 4 | 193.29 |
| static_constant | 87 | 87 | 0 | 26.77 |
| effective_witness_route | 292 | 146 | 146 | 23.61 |
| callable_declaration_contract | 1,126 | 339 | 933 | 7.65 |
| checked_static_body | 2 | 1 | 0 | 5.18 |
| source_formal_attachment | 326 | 326 | 0 | 2.83 |
| callable_definition | 636 | 316 | 320 | 2.29 |
| linked_name | 186 | 186 | 0 | 2.28 |

### measure — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 326 | 609 | 4 | 208.05 |
| static_constant | 87 | 87 | 0 | 27.84 |
| effective_witness_route | 292 | 146 | 146 | 23.66 |
| callable_declaration_contract | 1,126 | 339 | 933 | 8.51 |
| checked_static_body | 2 | 1 | 0 | 6.07 |
| source_formal_attachment | 326 | 326 | 0 | 2.85 |
| callable_definition | 636 | 316 | 320 | 2.57 |
| linked_name | 186 | 186 | 0 | 2.45 |

### weave — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,144 | 1,191 | 15 | 2,187.30 |
| callable_declaration_contract | 2,210 | 806 | 1,344 | 891.95 |
| field_signature | 132 | 132 | 0 | 240.83 |
| generic_conformance | 63 | 118 | 0 | 33.80 |
| declaration_surface | 222 | 222 | 0 | 17.36 |
| linked_name | 788 | 788 | 0 | 9.58 |
| callable_signature | 584 | 1,317 | 0 | 7.28 |
| effective_witness_route | 116 | 58 | 58 | 7.12 |

### weave — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 894 | 915 | 15 | 2,023.89 |
| callable_declaration_contract | 1,554 | 531 | 973 | 695.18 |
| field_signature | 106 | 106 | 0 | 193.98 |
| generic_conformance | 56 | 107 | 0 | 32.04 |
| declaration_surface | 135 | 135 | 0 | 15.09 |
| linked_name | 586 | 586 | 0 | 7.94 |
| effective_witness_route | 96 | 48 | 48 | 5.75 |
| callable_signature | 390 | 909 | 0 | 5.13 |

### weave-composable-api — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,460 | 1,514 | 49 | 1,787.06 |
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,276.92 |
| field_signature | 157 | 157 | 0 | 313.64 |
| declaration_surface | 185 | 185 | 0 | 24.21 |
| linked_name | 891 | 891 | 0 | 13.43 |
| generic_conformance | 92 | 93 | 0 | 10.11 |
| effective_witness_route | 152 | 76 | 76 | 9.95 |
| callable_signature | 628 | 1,493 | 0 | 9.90 |

### weave-composable-api — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,460 | 1,514 | 49 | 1,724.60 |
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,259.98 |
| field_signature | 157 | 157 | 0 | 312.73 |
| declaration_surface | 185 | 185 | 0 | 24.81 |
| linked_name | 891 | 891 | 0 | 14.40 |
| callable_signature | 628 | 1,493 | 0 | 10.07 |
| generic_conformance | 92 | 93 | 0 | 9.88 |
| effective_witness_route | 152 | 76 | 76 | 9.47 |
