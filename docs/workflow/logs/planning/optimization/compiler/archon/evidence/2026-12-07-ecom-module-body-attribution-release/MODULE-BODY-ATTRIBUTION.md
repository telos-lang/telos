# ecom semantic module-body attribution

Dataset: `2026-12-07-ecom-module-body-attribution-release`

Binary SHA-256: `49a3d8097a6d3a24ef490d4f71eb846420b11307b15566626b34ecb172dda278`

One detailed state-cold and one detailed state-warm fresh-process sample were recorded for `examples/ecom`. These are diagnostic attribution samples, not statistical speed qualification.

## Wall time

| State | Wall |
|---|---:|
| cold | 33,863.43 ms |
| warm | 13,745.39 ms |

Warm/cold: **0.406×**. As in prior Ecom evidence, the large state delta primarily reflects dependency artifact reuse; warm execution still performs one full root check capture.

## Warm semantic ownership

| Phase | Time | Share of semantic total |
|---|---:|---:|
| semantic.update.total | 5,050.392 ms | 100% |
| semantic.update.module_bodies | 3,619.101 ms | 71.66% |
| semantic.update.callable_bodies.downstream | 3,603.918 ms | 71.36% |
| semantic.update.callable_signatures | 485.370 ms | 9.61% |
| semantic.update.callable_bodies.initial | 332.703 ms | 6.59% |
| semantic.update.conformances | 183.369 ms | 3.63% |
| semantic.update.source_index | 180.059 ms | 3.57% |
| semantic.update.static_definitions | 111.821 ms | 2.21% |

Module-body nested children explain the bucket to effectively complete coverage:

| Module-body child | Time | Share of module bodies |
|---|---:|---:|
| callable bodies downstream | 3,603.918 ms | **99.58%** |
| module initializers | 8.440 ms | 0.23% |
| diagnostics | 3.882 ms | 0.11% |
| publication prep | 2.207 ms | 0.06% |
| module bindings | 0.650 ms | 0.02% |

## Provider-vs-driver gap

Warm CallableBody query totals:

- requests: **370**
- recomputed events: **478**
- invalidated: **180**
- measured recomputation: **667.638 ms**
- max recomputation: **12.131 ms**

The downstream phase is **3,603.918 ms**. Because the **667.638 ms** CallableBody recomputation total is aggregated across the entire semantic update (including the initial body phase), subtracting it from downstream wall gives a conservative lower bound: **at least 2,936.280 ms** of downstream time is outside measured CallableBody recomputation.

Therefore CallableBody provider execution can explain **at most 18.5%** of downstream wall time, and **at least 81.5%** belongs to pre-provider/query orchestration, replay, snapshots, convergence, publication or related driver work.

See [../../../../../../../plans/optimization/compiler/archon/analysis/module-body-downstream-attribution.md](../../../../../../../plans/optimization/compiler/archon/analysis/module-body-downstream-attribution.md) for the source audit and required next instrumentation.
