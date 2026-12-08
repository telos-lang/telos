# Archon performance attribution overview

Source directory: /Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned

Phase columns are inclusive durations. Query recompute time is diagnostic attribution and can overlap through nested queries.

## Run overview

| Package | State | Recorder ms | Toolchain ms | Universe section ms | Captures | Semantic update ms | Incremental graph ms | Query recompute ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 9,124.99 | 978.88 | 619.20 | 4 | 4,014.62 | 23.61 | 1,508.71 |
| ecom | state-warm-01 | 3,350.01 | 943.61 | 607.28 | 1 | 1,223.84 | 0.00 | 582.97 |

## Cold / warm comparison

| Package | Cold ms | Warm ms | Warm / cold | Cold captures | Warm captures | Cold semantic ms | Warm semantic ms | Cold graph ms | Warm graph ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | 9,124.99 | 3,350.01 | 0.367x | 4 | 1 | 4,014.62 | 1,223.84 | 23.61 | 0.00 |

## Semantic update stage attribution

These rows partition the coarse semantic update stages. Nested module-body child phases are excluded here and reported separately below.

| Package | State | Semantic total ms | Module bodies ms | Initial bodies ms | Signatures ms | Conformances ms | Static ms | Source index ms | Other stages ms | Unattributed ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 4,014.62 | 222.80 | 1,941.29 | 123.35 | 680.21 | 307.81 | 359.25 | 355.78 | 24.12 | 99.40% |
| ecom | state-warm-01 | 1,223.84 | 125.44 | 655.40 | 40.05 | 165.19 | 122.66 | 0.44 | 105.03 | 9.63 | 99.21% |

## Module-body drill-down

These child spans are nested inside semantic.update.module_bodies; do not add them to the parent duration.

| Package | State | Module bodies ms | Bindings ms | Initializers ms | Downstream bodies ms | Diagnostics ms | Publication prep ms | Residual ms | Coverage |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 222.80 | 1.67 | 30.93 | 176.68 | 8.65 | 4.86 | 0.01 | 100.00% |
| ecom | state-warm-01 | 125.44 | 0.61 | 9.70 | 109.34 | 3.62 | 2.17 | 0.00 | 100.00% |

## Incremental graph attribution

Node samples are persisted query nodes. Dependencies is the total persisted dependency-edge count. Node-capture timing encloses stable-key plus dependency conversion; stable-key sample count can exceed persisted-node count when a candidate is rejected after its primary key is converted.

| Package | State | Graph ms | Node samples | Stable-key ms | Dependency-key ms | Node-capture ms | Dependencies | Max deps/node |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| ecom | state-cold-01 | 23.61 | 5,232 | 8.41 | 3.68 | 12.97 | 3,909 | 10 |

## Top semantic query families

### ecom — state-cold-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 720 | 1,181 | 32 | 1,253.94 |
| callable_declaration_contract | 4,427 | 1,734 | 2,826 | 51.84 |
| effective_witness_route | 488 | 244 | 244 | 35.31 |
| static_constant | 125 | 125 | 0 | 33.73 |
| attribute_argument | 89 | 89 | 0 | 27.77 |
| linked_name | 1,819 | 1,819 | 0 | 18.52 |
| declaration_surface | 473 | 473 | 0 | 13.38 |
| callable_signature | 1,019 | 2,729 | 0 | 11.38 |

### ecom — state-warm-01

| Query kind | Requests | Recomputed | Direct reuse | Recompute ms |
|---|---:|---:|---:|---:|
| callable_body | 269 | 362 | 17 | 473.17 |
| attribute_argument | 89 | 89 | 0 | 33.07 |
| callable_declaration_contract | 1,465 | 680 | 738 | 25.66 |
| linked_name | 1,008 | 1,008 | 0 | 10.10 |
| static_constant | 38 | 38 | 0 | 8.21 |
| module_behavior_route | 612 | 612 | 0 | 5.13 |
| callable_signature | 415 | 989 | 0 | 4.79 |
| generic_conformance | 54 | 56 | 0 | 4.15 |
