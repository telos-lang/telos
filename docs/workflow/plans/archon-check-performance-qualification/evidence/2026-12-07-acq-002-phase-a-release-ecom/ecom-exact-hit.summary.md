# Archon performance report summary

- Run: `archon.check`
- Workload: `check`
- Observability: `detailed`
- Source revision: `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`
- Recorder elapsed: **3,535.543 ms**
- Spans: **16**
- Query metric rows: **0**

## Phase attribution

Exclusive time subtracts the **union** of direct-child intervals, so parallel child spans are not double-subtracted.

| Phase | Count | Inclusive ms | Exclusive ms | Max span ms |
|---|---:|---:|---:|---:|
| `universe_artifact.section_validation` | 1 | 1,176.888 | 1,176.888 | 1,176.888 |
| `package.check` | 1 | 822.042 | 796.779 | 822.042 |
| `archon.root_action` | 1 | 1,467.800 | 645.758 | 1,467.800 |
| `archon.toolchain_load.universe` | 1 | 1,959.433 | 593.999 | 1,959.433 |
| `universe_artifact.relocation` | 1 | 126.783 | 126.783 | 126.783 |
| `archon.toolchain_load.universe_digest` | 1 | 54.343 | 54.343 | 54.343 |
| `archon.command` | 1 | 3,535.538 | 53.180 | 3,535.538 |
| `universe_artifact.container_validation` | 1 | 50.669 | 50.669 | 50.669 |
| `package.graph_realization` | 1 | 25.263 | 25.263 | 25.263 |
| `universe_artifact.file_read` | 1 | 11.092 | 11.092 | 11.092 |
| `archon.dependency_resolution` | 1 | 0.365 | 0.365 | 0.365 |
| `archon.project_discovery` | 2 | 0.312 | 0.312 | 0.244 |
| `archon.toolchain_load.total` | 1 | 2,013.881 | 0.086 | 2,013.881 |
| `archon.toolchain_load.definition` | 1 | 0.020 | 0.020 | 0.020 |
| `universe_artifact.publication` | 1 | 0.002 | 0.002 | 0.002 |

## Recorder coverage

- Root-span union: **3,535.538 ms**
- Recorder time outside root spans: **0.005 ms**

## Counters

| Counter | Value |
|---|---:|
| `type_store_intern_requests` | 12,196 |
| `type_store_intern_misses` | 7,704 |
| `type_store_intern_hits` | 4,492 |
| `type_relation_memo_misses` | 677 |
| `type_relation_pairs_evaluated` | 677 |
| `type_relation_steps` | 677 |
| `type_relation_subtype_checks` | 665 |
| `relation_hit_assumption_hashes` | 656 |
| `type_normalization_calls` | 28 |
| `prior_object_read_count` | 4 |

