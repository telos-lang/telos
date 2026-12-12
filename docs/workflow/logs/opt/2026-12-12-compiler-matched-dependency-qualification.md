# Compiler optimization — matched dependency workload qualification

Date: 2026-12-12
Status: MEASURED_VERIFIED (matched debug workload; full-container determinism and release open)
Source: `perf/compiler-optimization`, HEAD `2419e4ca6` plus uncommitted changes. No implementation merged into `feat/const-data`.

## Controls and provenance

Actual Testkit, Hypothesis and Measure dependency sources; copied Ecom root replaced with a minimal control. Full dependency products (Ticket 04 experiment disabled). Same binary, Universe and source paths within each pair; reset disposable generated state and restore lockfiles. Earlier optimizations including Ticket 24 fixed in both arms. Reference paths only in perf-observability builds: TELOS_PERF_SCAN_METADATA_CALLABLES=1, TELOS_PERF_SCAN_TYPE_ROOTS=1, TELOS_PERF_SCAN_BINDING_OCCURRENCES=1. No release build.

- Binary SHA-256: `f4cf36435c61f4236dd9031dbd9eb267b7787598a19207893605d832143c2243`
- Universe SHA-256: `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`
- [Reproduction harness](results/debug-2026-12-12/qualification/matched.py)
- [Raw qualification report](results/debug-2026-12-12/qualification/README.md)
- [Detailed and first recorder-off samples](results/debug-2026-12-12/qualification/dependency-control/samples.json)
- [Opposite-order repeat and section hashes](results/debug-2026-12-12/qualification/dependency-repeat/samples.json)
- [Final runtime identity regression](results/debug-2026-12-12/qualification/runtime-identity.log)
- [Final binding join regression](results/debug-2026-12-12/qualification/binding-recheck.log)

## Results

All eight cold checks succeeded. Two recorder-disabled pairs (opposite ordering):

| Pair | Reference ms | Optimized ms |
|---|---:|---:|
| 1 | 26233.810 | 22427.439 |
| 2 | 27711.248 | 22792.214 |
| Median | 26972.529 | 22609.826 |

Median reduction: 16.17%; 4362.703 ms saved; 1.19x. Two pairs only, not quiet-host statistical certification. All timings debug, same observability-enabled binary with recorder disabled for these pairs.

| Detailed phase | Reference all-scans ms | Optimized ms |
|---|---:|---:|
| Wall | 25257.934 | 22952.477 |
| VM creation | 4285.915 | 2385.300 |
| Compiler projection | 4215.098 | 3271.289 |
| Root registration (nested) | 760.827 | 439.761 |

Isolated reference arms: VM-only scan 4,780.349 ms VM creation (50.1% lower optimized); projection-only scan 4,240.785 ms compiler projection (22.9% lower optimized), 756.801 ms root registration (41.9% lower optimized). Do not add nested phase savings or independently attribute the joint 23/28 measurement.

| Count | Reference | Optimized |
|---|---:|---:|
| Metadata candidate visits | 9,727,182 | 22,014 |
| Metadata bind requests | 3,294 | 3,294 |
| Binding target lookups | 541,502 | 23,878 |
| Occurrence writes | 4,447 | 4,447 |

Three metadata indexes built in 22.866 ms, processing 8,859 rows. Peak RSS varied: recorder-off reference 1,240,694,784 / 1,065,385,984 bytes; optimized 1,268,285,440 / 1,148,420,096 bytes. These are process peaks, not isolated allocation costs.

## Parity and remaining gates

Second recorder-off pair: MODULE_WORLD, SEMANTIC_WORLD, QUERY_IMAGE, EXECUTABLE and ATTRIBUTES exact bytes for all three packages. Measure METADATA and full container match; Testkit/Hypothesis METADATA differs. Earlier reference-arm container hashes varied too; cause not isolated, no proven optimization regression or full determinism claim. Expanded metadata authority, duplicate ordinal, cross-VM/GC and binding join regressions passed. The canonical linkage fixture remained blocked in setup. The broader source-index failures from the prior tranche reproduced in the 26/27 rollback control.

The two missing data_semantics arguments in checked_body_roundtrip.rs required a temporary build-only shim; restoration verified. No Stable Tuples repair. Full Ecom root, broad edit/revert, allocation/hostile-artifact, metadata determinism, release and workspace certification remain open. No new source implementation changes in const-data.

## Individual records

- [2026-12-12-runtime-index-metadata-callables-by-pool.md](2026-12-12-runtime-index-metadata-callables-by-pool.md)
- [2026-12-12-lowering-index-binding-occurrences-by-source-site.md](2026-12-12-lowering-index-binding-occurrences-by-source-site.md)
- [2026-12-12-lowering-skip-empty-formal-binding-attachments.md](2026-12-12-lowering-skip-empty-formal-binding-attachments.md)
- [2026-12-12-semantic-register-type-roots-entry.md](2026-12-12-semantic-register-type-roots-entry.md)
- [2026-12-12-runtime-resolve-universe-bindings-once.md](2026-12-12-runtime-resolve-universe-bindings-once.md)
