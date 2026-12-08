# Archon performance attribution overview

Source directory: /Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-attribution

Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.

## Run overview

| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 9,202.01 | 976.75 | 637.16 | 4 | 4,055.84 | 22.19 | 1,531.35 |
| ecom | state-warm-01 | 8,704.68 | 929.31 | 600.12 | 4 | 3,885.75 | 21.89 | 1,442.86 |

## Cold / warm comparison

| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | 9,202.01 | 8,704.68 | 0.946x | 4 | 4 | 4,055.84 | 3,885.75 | 22.19 | 21.89 |

## Semantic update stage attribution

These rows partition the coarse semantic update stages. Nested module-body child phases are excluded here and reported separately below.

| Package | State | Semantic total ms | Module bodies ms | Initial bodies ms | Signatures ms | Conformances ms | Static ms | Source index ms | Other stages ms | Unattributed ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 4,055.84 | 233.45 | 1,969.80 | 117.89 | 685.15 | 300.35 | 369.74 | 354.87 | 24.58 | 99.39% |
| ecom | state-warm-01 | 3,885.75 | 218.85 | 1,856.36 | 117.13 | 677.78 | 294.60 | 351.54 | 346.25 | 23.24 | 99.40% |

## Module-body drill-down

These child spans are nested inside semantic.update.module_bodies; do not add them to the parent duration.

| Package | State | Module bodies ms | Bindings ms | Initializers ms | Downstream bodies ms | Diagnostics ms | Publication prep ms | Residual ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 233.45 | 1.72 | 37.07 | 181.60 | 8.43 | 4.63 | 0.01 | 100.00% |
| ecom | state-warm-01 | 218.85 | 1.69 | 30.99 | 172.99 | 8.54 | 4.63 | 0.00 | 100.00% |

## Incremental graph attribution

Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count. Node-capture timing encloses stable-key plus dependency conversion; stable-key sample count can exceed persisted-node count when a candidate is rejected after its primary key is converted.

| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 22.19 | 5,232 | 8.99 | 3.67 | 13.56 | 3,909 | 10 |
| ecom | state-warm-01 | 21.89 | 5,232 | 8.67 | 3.71 | 13.35 | 3,909 | 10 |

## Top semantic query families

### ecom — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 720 | 1,181 | 32 | 1,278.88 |
| callable_declaration_contract | 4,427 | 1,734 | 2,826 | 50.01 |
| effective_witness_route | 488 | 244 | 244 | 36.76 |
| static_constant | 125 | 125 | 0 | 31.85 |
| attribute_argument | 89 | 89 | 0 | 27.34 |
| linked_name | 1,819 | 1,819 | 0 | 18.46 |
| declaration_surface | 473 | 473 | 0 | 13.16 |
| callable_signature | 1,019 | 2,729 | 0 | 11.06 |

### ecom — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 720 | 1,181 | 32 | 1,195.85 |
| callable_declaration_contract | 4,427 | 1,734 | 2,826 | 50.24 |
| effective_witness_route | 488 | 244 | 244 | 35.18 |
| static_constant | 125 | 125 | 0 | 31.95 |
| attribute_argument | 89 | 89 | 0 | 27.24 |
| linked_name | 1,819 | 1,819 | 0 | 17.94 |
| declaration_surface | 473 | 473 | 0 | 13.07 |
| callable_signature | 1,019 | 2,729 | 0 | 11.06 |
