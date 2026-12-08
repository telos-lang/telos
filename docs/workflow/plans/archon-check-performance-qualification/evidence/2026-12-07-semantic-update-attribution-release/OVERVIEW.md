# Archon performance attribution overview

Source directory: /Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-07-semantic-update-attribution-release

Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.

## Run overview

| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 5,975.87 | 2,030.16 | 1,209.25 | 1 | 2,798.20 | 946.74 | 1,145.19 |
| cli | state-warm-01 | 6,130.77 | 2,123.68 | 1,251.33 | 1 | 2,988.60 | 865.36 | 1,288.75 |
| measure | state-cold-01 | 8,911.61 | 2,431.75 | 1,398.69 | 1 | 3,107.14 | 3,156.63 | 284.20 |
| measure | state-warm-01 | 8,467.43 | 2,058.44 | 1,260.03 | 1 | 2,984.86 | 3,233.26 | 272.11 |
| weave-composable-api | state-cold-01 | 25,961.27 | 2,006.69 | 1,208.99 | 1 | 12,244.10 | 11,372.12 | 3,329.84 |
| weave-composable-api | state-warm-01 | 25,744.87 | 2,012.12 | 1,202.40 | 1 | 12,097.93 | 11,342.47 | 3,298.46 |

## Cold / warm comparison

| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | 5,975.87 | 6,130.77 | 1.026x | 1 | 1 | 2,798.20 | 2,988.60 | 946.74 | 865.36 |
| measure | 8,911.61 | 8,467.43 | 0.950x | 1 | 1 | 3,107.14 | 2,984.86 | 3,156.63 | 3,233.26 |
| weave-composable-api | 25,961.27 | 25,744.87 | 0.992x | 1 | 1 | 12,244.10 | 12,097.93 | 11,372.12 | 11,342.47 |

## Semantic update stage attribution

These rows partition the coarse semantic update stages. Nested module-body child phases are excluded here and reported separately below.

| Package | State | Semantic total ms | Module bodies ms | Initial bodies ms | Signatures ms | Conformances ms | Static ms | Source index ms | Other stages ms | Unattributed ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 2,798.20 | 1,459.64 | 676.91 | 459.20 | 50.05 | 3.87 | 84.83 | 61.17 | 2.53 | 99.91% |
| cli | state-warm-01 | 2,988.60 | 1,561.91 | 702.32 | 521.83 | 50.97 | 4.08 | 83.65 | 61.18 | 2.65 | 99.91% |
| measure | state-cold-01 | 3,107.14 | 1,749.64 | 489.01 | 78.57 | 417.97 | 184.84 | 93.00 | 88.68 | 5.43 | 99.83% |
| measure | state-warm-01 | 2,984.86 | 1,719.21 | 431.68 | 71.07 | 386.50 | 198.11 | 92.35 | 80.33 | 5.63 | 99.81% |
| weave-composable-api | state-cold-01 | 12,244.10 | 6,437.00 | 3,244.96 | 1,781.72 | 260.24 | 17.99 | 307.18 | 183.64 | 11.37 | 99.91% |
| weave-composable-api | state-warm-01 | 12,097.93 | 6,358.17 | 3,188.46 | 1,764.84 | 253.42 | 19.50 | 309.34 | 192.06 | 12.13 | 99.90% |

## Incremental graph attribution

Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count. Node-capture timing encloses stable-key plus dependency conversion; stable-key sample count can exceed persisted-node count when a candidate is rejected after its primary key is converted.

| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| cli | state-cold-01 | 946.74 | 1,011 | 504.02 | 396.92 | 896.90 | 1,082 | 8 |
| cli | state-warm-01 | 865.36 | 1,011 | 462.83 | 356.27 | 814.55 | 1,082 | 8 |
| measure | state-cold-01 | 3,156.63 | 1,866 | 1,927.62 | 1,209.35 | 3,132.70 | 1,171 | 6 |
| measure | state-warm-01 | 3,233.26 | 1,866 | 1,969.25 | 1,244.12 | 3,208.31 | 1,171 | 6 |
| weave-composable-api | state-cold-01 | 11,372.12 | 3,791 | 6,251.59 | 4,423.55 | 10,510.58 | 3,892 | 7 |
| weave-composable-api | state-warm-01 | 11,342.47 | 3,791 | 6,233.72 | 4,412.13 | 10,484.50 | 3,892 | 7 |

## Top semantic query families

### cli — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 349 | 351 | 0 | 717.90 |
| callable_declaration_contract | 564 | 222 | 347 | 308.23 |
| field_signature | 47 | 47 | 0 | 88.44 |
| generic_conformance | 15 | 37 | 0 | 13.65 |
| declaration_surface | 53 | 53 | 0 | 4.79 |
| effective_witness_route | 14 | 7 | 7 | 3.21 |
| linked_name | 200 | 200 | 0 | 2.58 |
| callable_signature | 177 | 401 | 0 | 2.03 |

### cli — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 349 | 351 | 0 | 805.27 |
| callable_declaration_contract | 564 | 222 | 347 | 350.21 |
| field_signature | 47 | 47 | 0 | 100.71 |
| generic_conformance | 15 | 37 | 0 | 14.02 |
| declaration_surface | 53 | 53 | 0 | 4.90 |
| linked_name | 200 | 200 | 0 | 3.49 |
| effective_witness_route | 14 | 7 | 7 | 3.22 |
| callable_signature | 177 | 401 | 0 | 2.44 |

### measure — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 326 | 609 | 4 | 203.41 |
| static_constant | 87 | 87 | 0 | 25.09 |
| effective_witness_route | 292 | 146 | 146 | 24.80 |
| callable_declaration_contract | 1,126 | 339 | 933 | 8.48 |
| checked_static_body | 2 | 1 | 0 | 4.64 |
| source_formal_attachment | 326 | 326 | 0 | 2.58 |
| callable_definition | 636 | 316 | 320 | 2.58 |
| linked_name | 186 | 186 | 0 | 2.39 |

### measure — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 326 | 609 | 4 | 192.79 |
| static_constant | 87 | 87 | 0 | 26.36 |
| effective_witness_route | 292 | 146 | 146 | 22.61 |
| callable_declaration_contract | 1,126 | 339 | 933 | 7.78 |
| checked_static_body | 2 | 1 | 0 | 5.98 |
| source_formal_attachment | 326 | 326 | 0 | 2.62 |
| callable_definition | 636 | 316 | 320 | 2.40 |
| linked_name | 186 | 186 | 0 | 2.14 |

### weave-composable-api — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,460 | 1,514 | 49 | 1,686.00 |
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,243.75 |
| field_signature | 157 | 157 | 0 | 312.30 |
| declaration_surface | 185 | 185 | 0 | 24.06 |
| linked_name | 891 | 891 | 0 | 13.17 |
| effective_witness_route | 152 | 76 | 76 | 9.72 |
| callable_signature | 628 | 1,493 | 0 | 9.70 |
| generic_conformance | 92 | 93 | 0 | 9.50 |

### weave-composable-api — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 1,460 | 1,514 | 49 | 1,674.37 |
| callable_declaration_contract | 2,420 | 844 | 1,544 | 1,227.80 |
| field_signature | 157 | 157 | 0 | 309.45 |
| declaration_surface | 185 | 185 | 0 | 23.86 |
| linked_name | 891 | 891 | 0 | 12.66 |
| callable_signature | 628 | 1,493 | 0 | 9.67 |
| generic_conformance | 92 | 93 | 0 | 9.47 |
| effective_witness_route | 152 | 76 | 76 | 9.05 |
