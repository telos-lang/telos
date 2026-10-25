# Stream S3 Walkthrough — Universe development loop on the engine

**Date:** 2026-10-25
**Slice:** ARTF002.S3
**Status:** COMPLETE
**Verification:** FOCUSED_TESTED

## Summary of Changes

Stream S3 integrates the incremental compilation engine with the canonical Universe build and consumer paths.

1. **Incremental Engine Universe Source Scanning (`phalcom-core/src/incremental/engine.rs`)**:
   - `scan_and_hash_sources` branches on `request.package_name == "universe"`:
     - Leverages `UniverseSourceProvider::new()` to iterate over Universe modules.
     - Computes module content digests using `DOMAINS_SOURCE`.
     - Maintains `SourceStatIndex` caching entries across builds.
     - Uses `universe_source_digest()` as the `whole_source_digest`.
   - Added D9 first-generation adoption and divergence check in step 9 of `build_with_compiler`.

2. **Universe Artifact Store Integration (`phalcom-core/src/modules/universe_artifact_store.rs`)**:
   - Added `PHALCOM_UNIVERSE_STATE` environment variable support and helpers `configured_universe_state_path()` / `configured_universe_state_dir()`.
   - Implemented `build_universe_artifact` and `ensure_universe_artifact` delegating to `IncrementalBuilder::build_with_compiler`.
   - Implemented `check_universe_artifact_freshness` for checking artifact and state freshness against running producer fingerprints (`PRODUCER`).
   - Updated `load_fresh` to check generation manifest freshness against `PRODUCER`.
   - Updated `resolve_configured_universe_artifact` in development mode to call `ensure_universe_artifact`, and in strict mode to fail with actionable guidance to run `telos universe ensure`.
   - Updated `regenerate_universe_artifact` to invoke `build_universe_artifact`.

3. **CLI Commands**:
   - `telos-cli`:
     - Added `telos universe ensure --state <dir> --output <file> [--explain]` and `telos universe build --state <dir> --output <file> [--fresh] [--explain]`.
     - Implemented in `telos-cli/src/universe.rs` and wired into dispatch.
   - `phalcom`:
     - Added `--state`, `--fresh`, and `--explain` flags to `phalcom artifact universe`.

4. **Workflow Hooks (`scripts/test.sh`, `scripts/verify.sh`)**:
   - Added `preflight_universe` before Universe-bootstrapping test lanes (`core`, `lang`, `lsp`, `repl`, `invariants`) ensuring `artifacts/universe.telosc` is fresh using `telos universe ensure`.
   - Added preflight step to `scripts/verify.sh`.

5. **Verification Suite (`phalcom-core/tests/incremental.rs`)**:
   - `uic_01_ensure_twice_no_edit_is_unchanged`: 2nd ensure is `Disposition::Unchanged`, artifact mtime unchanged.
   - `uic_06_concurrent_consumers_stale_artifact`: 16 threads race to ensure on cold state; exactly 1 build runs, 15 report `Unchanged`, all resolve same generation.
   - `uic_07_failed_update_publishes_nothing`: simulated compilation error publishes no generation, leaves current pointer and projection untouched.
   - `uic_08_strict_consumer_fails_with_ensure_command`: strict consumer on stale or missing artifact fails with explicit instruction containing `telos universe ensure`.

## Verification Results

- `cargo test -p telos-producer-fingerprint`: 4/4 PASS (0.20s)
- `cargo test -p phalcom-modules --test live_source`: 3/3 PASS (0.03s)
- `cargo test -p phalcom-core --test incremental`: 10/10 PASS (0.73s)
- CLI run: `cargo run -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc --explain`
  - 1st run: `Cold(NoState)` (generation established in 33s)
  - 2nd run: `Unchanged` in 0.36s
