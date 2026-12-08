# Archon check — exact no-op root check via validated semantic freshness (Phase A)

Date: 2026-12-07  
Subplan/task: [ACQ-002](../../plans/archon-check-performance-qualification/tickets/ACQ-002-exact-noop-root-check.md)  
Status: MEASURED_VERIFIED (Phase A only; Phase B intentionally deferred)  
Source: `feat/const-data` at `72e22ce169a5d7aa43a2ab25141b6c4ec0a97746`  
Release binary: `/Users/altunhasanli/telos-perf-targets/archon-perf-observability-7c6897a4d76f/release/archon.acq-72e22ce169a5` (`c858d65147fc88f9e8cc11f50f559fe4fcbbe3d600f760744e7e4d3c7746ce3d`)

## Problem and baseline

`archon check` bypassed package-local incremental state and ran full root semantic capture even when a prior validated build artifact in `<package>/.telos` already matched the exact source modules, Universe authority, configuration, dependencies, and `frontend`/`semantic`/`shared` producer fingerprints.

## Implemented change

1. Added `IncrementalBuilder::probe_semantic_freshness` in `telos-core/src/incremental/engine.rs`. It verifies `GenerationManifest` identity, `frontend`/`semantic`/`shared` producer fingerprints (allowing `lowering`/`container` changes), exact `module_fingerprints`, sorted dependency/Universe/configuration digests, content-addressed prior object integrity, and independent artifact admission via `validate_cached`.
2. Factored `package_incremental_inputs` and added `check_package_with_state` in `telos-core/src/toolchain/execute.rs` (re-exported in `telos-core/src/toolchain/mod.rs`), delegating to `check_package_from_resolved_graph` on any miss or admission failure.
3. Wired all three `BuildAction::Check` call sites in `archon/src/build.rs` to `check_package_with_state`.

## Verification

- `cargo test -p telos-core --test incremental`: 14/14 passed, including `semantic_freshness_probe_respects_producer_families_and_admission` (covers hit, lowering/container hit, frontend/semantic/shared miss, source edit/revert, corrupt object miss, and admission rejection).
- Debug `archon build -> archon check -> edit -> check -> revert -> check` verified exact hit (`package.capture.total = 0`, `semantic.update.total = 0`), miss on edit (`package.capture.total = 1`, exit 65 with exact diagnostic), and hit again on revert (`package.capture.total = 0`).
- Release `ecom` exact-hit qualification (`archon build` followed by `archon check`, `archon.acq-72e22ce169a5`):
  - Observer-off exact-hit median (`n=5`): **3,498.37 ms** (`[3539.6, 3517.1, 3489.37, 3466.93, 3498.37]`), vs `7,078.82 ms` warm no-prior-root-artifact check and `14,252.47 ms` baseline.
  - Detailed attribution (`ecom-exact-hit.summary.md`): `package.check = 822.042 ms`, `package.capture.total = 0`, `semantic.update.total = 0`, `package.incremental_graph = 0`, `prior_object_read_count = 4`.

Evidence: `docs/workflow/plans/archon-check-performance-qualification/evidence/2026-12-07-acq-002-phase-a-release-ecom/`.

## Remaining risks and follow-up

Phase B (`check -> check` without a prior `build`) remains deferred until a separately namespaced compiler-only semantic artifact can be measured and admitted without irrelevant lowering cost.
