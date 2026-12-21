# Rank 14 — opt.semantic.probe-local-exact-reuse: Sound Probe-Local Exact Semantic Helper Reuse

- **Ticket:** `opt.semantic.probe-local-exact-reuse` (`docs/workflow/plans/optimization/compiler/coordination/`)
- **Status:** `IMPLEMENTED / FOCUSED_TESTED`
- **Verified on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. Removed the unsafe/disabled `ProbeBlockCacheEntry` and `CheckingContext::probe_block_cache` from `telos-semantic/src/checker/context.rs` and updated `telos-semantic/src/checker/control.rs`.
2. Created `telos-semantic/src/checker/probe_helpers.rs` defining `ProbeSubstitutionKey`, `ProbeSubstitutionCache`, `ProbeConformanceCache`, and `ProbeHelperCaches` owned by `CheckerControl::probe_helpers`.
3. Added `CheckingContext::substitute_type` and `CheckingContext::query_generic_conformance_proof_cached` and wired them into `telos-semantic/src/checker/call.rs` and `telos-semantic/src/checker/algebraic_realization.rs` while keeping exact dependency recording on both hits and misses.

## Verification
- `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::` -> **154 passed, 0 failed** (including `checker::probe_helpers::tests::probe_substitution_cache_reuses_exact_results_and_isolates_distinct_bindings`).
