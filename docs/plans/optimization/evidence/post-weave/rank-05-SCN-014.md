# Rank 5 — SCN-014: Reorder Cheap Freshness & Remove Duplicate Object Reads

- **Ticket:** [SCN-014](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/tasks/closed/semantic-compilation-next-wave/SCN-014-freshness-order-and-projection.md)
- **Status:** Implemented & Verified

## What Changed

1. **Manifest-first classification before prior object I/O ([engine.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/incremental/engine.rs#L350-L530)):**
   - Reordered `IncrementalBuilder::build_inner` so manifest loading, source scanning/hashing, `build_key` computation, hard-cold checks (`Forced`, `NoState`, `Producer(Frontend|Semantic|Shared)`), `!supports_warm_start`, and the caller's manifest-only warm-start eligibility hook (`check_warm_eligible`) execute **before** reading `state.object_path(...)`, running `validate_cached`, or calling `state.load_query_graph(...)`.
   - `state.load_query_graph(...)` now runs **only** when `candidate_warm_disposition == Some(Disposition::Incremental)` and `validate_cached` succeeded.
   - Projection repair on `Disposition::Unchanged` writes directly from the already-read `&bytes` buffer instead of re-reading `state.object_path(&prev.artifact_digest)`.
2. **Package manifest-only warm-start eligibility ([execute.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/toolchain/execute.rs#L280-L320)):**
   - Moved `canonical_framework.is_some()` and `old_deps != new_deps` rejection into `check_warm_eligible` so dependency-changed warm candidates fail closed with `ColdCause::WarmStartRejected("package dependencies changed")` without reading or admitting the prior object.

## Verification

Command:
```sh
RUSTFLAGS='' cargo test -p telos-core --test incremental && RUSTFLAGS='' cargo test -p telos-core --test core modules::plan_parity
```
Result: All `incremental` tests (12/12 + `uic_01_ensure_twice_no_edit_is_unchanged` serially) and `modules::plan_parity` passed.
