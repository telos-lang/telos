# MATCH001.C3.P2 Walkthrough — Bounded Record, Canonical Sequence & Map Coverage

## Changes Made
- `telos-semantic/src/checker/coverage/record_domain.rs` (new): implemented demand-driven bounded optional-field splitting (`useful_record_domain`) over referenced optional keys `O_active` plus `ExtraState` (`Empty`/`NonEmpty`), preventing exponential blowup on wide optional records (`MC-PROD-04`).
- `telos-semantic/src/checker/coverage/pattern.rs` & `mod.rs`: added `CoveragePattern::{Record, MapEmpty, MapAny, MapSubset}` and exported `record_domain`.
- `telos-semantic/src/checker/pattern.rs`: updated `coverage_pattern_for_resolution` to emit `CoveragePattern::Record`, `MapEmpty`, `MapAny`, and `MapSubset`.
- `telos-semantic/src/checker/coverage/domain.rs`:
  - Replaced spelling-based `origin_decl.name == "List"` with canonical `CoreDeclarationIds::{list, array, vector}` and exact length decomposition for `Vector<T, ConstInt(n)>` (`R6`).
  - Added `ConstructorHead::{MapEmpty, MapNonEmpty}` decomposition for canonical `core_ids.map`.
- `telos-semantic/src/checker/coverage/usefulness.rs`:
  - Wired `useful_record_domain` for `TypeData::Record` subjects.
  - Added `MapEmpty`, `MapAny`, and `MapSubset` handling (subset never covers `MapEmpty` or `MapNonEmpty`, `MC-COL-03`).
  - Normalized `[*r]` directly to `r` in both `useful_internal` and `case_matches_pattern`.

## Verification
- `cargo test -p telos-semantic --lib checker::coverage` — **11 passed; 0 failed**.
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_CORPUS_SINGLE=1 TELOS_CORPUS_CASE=patterns/products/record_optional_partitioning.telos cargo test -p telos-core --test language-corpus corpus::run_selected_case -- --exact --nocapture` — **0 pattern errors / 0 non-exhaustive / completed cleanly** on 30 optional fields (blocked solely by pre-existing dirty-tree Universe WIP `4 [associated.generic.underconstrained]`).
