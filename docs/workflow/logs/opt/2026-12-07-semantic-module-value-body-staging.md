# Semantic analysis — restore dependency-sensitive module-value body staging

Date: 2026-12-07  
Subplan/task: [ACQ-003](../../plans/archon-check-performance-qualification/tickets/ACQ-003-dependency-sensitive-module-value-body-staging.md)  
Status: MEASURED_VERIFIED (combined release wall-time with ACQ-001; isolated phase and counter attribution verified)  
Source: `feat/const-data` at `a542d8eec1a3a1fbe4d1f0991961da52875101d3` (certified in `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`)  
Release binary: `/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.acq-72e22ce169a5` (`c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d`)

## Problem and baseline

Merge `f1d2b6dc7` reintroduced `has_module_value_environment: bool` into `CallableBodyFormalInputFingerprint` and passed `module_values: None` during `SemanticUpdateCallableBodiesInitial`. That forced a wholesale late second pass (`SemanticUpdateCallableBodiesDownstream`) across every callable in the package even when a body never read any module value (`3,603.918 ms` on warm `ecom`, `6,254.025 ms` on warm `weave-composable-api`). Top-level `<module-behavior>` functions were also deferred entirely to `SemanticUpdateCallableBodiesDownstream`, triggering additional downstream convergence.

## Implemented change

1. Removed `has_module_value_environment` from `CallableBodyFormalInputFingerprint` (`telos-semantic/src/db/fingerprint.rs`) and its callers in `telos-semantic/src/db/query.rs`.
2. In `telos-semantic/src/session.rs`, constructed and published preliminary `ModuleStaticBindings` (reusing retained snapshot bindings for unchanged modules and `ModuleStaticBindingIndex::from_catalog` plus `upsert_imported_binding` for active modules) via `query_module_static_bindings` before `SemanticUpdateCallableBodiesInitial`.
3. Passed `module_values: Some(...)` across all initial body-checking passes and moved top-level module-function checking into `SemanticUpdateCallableBodiesInitial`.
4. Updated `SemanticUpdateCallableBodiesDownstream` to exclude `<main>` and treat all current `QueryKey::CallableBody` entries as `participating_bodies`, so only bodies with stale dependency edges (actual readers of changed `ModuleStaticBindings`) or unfinalized bodies run downstream.
5. Wired `SemanticCallableBodyDownstreamPassQueries` and `SemanticCallableBodyModulePassQueries` counters.

## Verification

- `cargo test -p telos-semantic --test semantic qualified_module_value_dependencies`: passed.
- `cargo test -p telos-semantic --test semantic module_value_staging_executes_nonreaders_once`: passed (verifies non-readers execute once on cold update and 0 times on module-value type edits, while readers revalidate and recover on revert).
- `cargo test -p telos-semantic --test semantic semantic::families::invocation`: 21/21 passed.
- `cargo test -p telos-semantic --test semantic incremental::db`: 14/14 passed.
- Detailed release attribution (`archon.acq-72e22ce169a5` vs `49a3d8097a6d`):

| Package | Downstream before | Downstream after | Module-pass queries |
|---|---:|---:|---:|
| `cli` | 1,277.107 ms | 6.501 ms | 0 |
| `measure` | 1,878.926 ms | 224.348 ms | 38 |
| `ecom` | 3,603.918 ms | 327.960 ms | 28 |
| `weave-composable-api` | 6,254.025 ms | 37.520 ms | 0 |

Evidence: `docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-07-acq-001-003-release-attribution/`.

## Remaining risks and follow-up

Deep `callable_signatures.clone()` inside body-pass loops (ACQ-004) and duplicate formal-dependency replay (ACQ-005) remain open as secondary candidates now that the wholesale late pass is gone.
