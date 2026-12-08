# Archon check — specialize check-only capture and skip discarded compiler-image work

Date: 2026-12-07  
Subplan/task: [ACQ-001](../../plans/archon-check-performance-qualification/tickets/ACQ-001-check-only-incremental-graph-elision.md)  
Status: MEASURED_VERIFIED (combined release wall-time with ACQ-003; isolated structural counts verified)  
Source: `feat/const-data` at `c3f49906fb79a4737aa62175b6d86fb731a9d819` (certified in `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`)  
Release binary: `/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.acq-72e22ce169a5` (`c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d`)

## Problem and baseline

`check_package_from_resolved_graph` called `capture_resolved_graph(...).map(|_| ())`, which constructed a full `PackageCompilerImage` under `SemanticProductRequest::canonical_compiler_image()`, built `DocumentationIndex`, and captured and canonicalized a portable `IncrementalQueryGraphV1` before discarding the entire image. On warm `ecom` (`49a3d8097a6d` baseline), `package.incremental_graph` alone took `5,359.011 ms`, `semantic.update.source_index` took `180.059 ms`, and `semantic.update.formal_projection` took `23.558 ms`.

## Implemented change

1. Added `PackageCaptureMode::{CheckOnly, CompilerImage}` and `PackageCompilerImage::check_resolved_root` in `telos-core/src/modules/package_image.rs`, routing `check_package_from_resolved_graph` in `telos-core/src/modules/package_executable.rs` through `CheckOnly`.
2. Returned early right after `reject_owned_query_terminals` and `reject_owned_errors`, skipping `DocumentationIndex::build_from_sources`, `capture_incremental_graph`, and `PackageCompilerImage` construction on `CheckOnly`.
3. Added `SemanticProductRequest::check_minimal()` in `telos-semantic/src/request.rs` (`source_semantics: None`, `presentation: None`, `advisory: None`, `canonical_static_programs: false`) and selected it for `PackageCaptureMode::CheckOnly`.

## Verification

- `cargo test -p telos-semantic --lib request::`: 5/5 passed (`check_minimal_requests_no_optional_products`).
- Diagnostic parity check on a type/const error fixture: `archon check` and `archon build` produced identical diagnostics, source spans, guidance, and exit code (`65`).
- Detailed release attribution (`archon.acq-72e22ce169a5`) across `cli`, `measure`, `ecom`, and `weave-composable-api`:

| Metric (warm `ecom`) | Baseline (`49a3d8097a6d`) | After (`72e22ce169a5`) | Notes |
|---|---:|---:|---|
| `package.incremental_graph` | 5,359.011 ms | 0 ms (not emitted) | count = 0 |
| `incremental_graph.canonicalization` | 5,359.010 ms | 0 ms (not emitted) | count = 0 |
| `package.documentation` | >0 ms | 0 ms (not emitted) | count = 0 |
| `semantic.update.source_index` | 180.059 ms | 0.405 ms | span shell only |
| `semantic.update.formal_projection` | 23.558 ms | 0.507 ms | span shell only |

Combined observer-off release wall-time medians (`n=3` cold, `n=5` warm, matched host) with ACQ-003:
- `cli`: warm `5,681.30 ms -> 4,103.60 ms` (1.38x)
- `measure`: warm `8,303.30 ms -> 3,671.56 ms` (2.26x)
- `ecom`: warm `14,252.47 ms -> 7,078.82 ms` (2.01x); cold `34,324.42 ms -> 23,254.78 ms` (1.48x)
- `weave-composable-api`: warm `27,224.69 ms -> 8,612.66 ms` (3.16x)

Evidence: `docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-07-acq-001-003-release-attribution/` and `2026-12-07-acq-001-003-release-walltime/`.

## Remaining risks and follow-up

`CanonicalSemanticQueryImage::freeze_scoped` and `aggregate_dependency_fingerprints_scoped` are still retained on `CheckOnly` to preserve `reject_owned_query_terminals` parity. If a future diagnostic or terminal check can run directly on `SemanticDb`, those freeze steps can also be specialized.
