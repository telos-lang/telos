# Semantic candidate discovery — conformance and trait-selector indexing

Date: 2026-12-07

Subplan/task: [opt.semantic.candidate-index](../../tasks/open/opt.semantic.candidate-index.md) · [opt.semantic.open-world-candidate-buckets](../../tasks/open/opt.semantic.open-world-candidate-buckets.md)

Status: STRUCTURAL_VERIFIED

Source: `feat/const-data` (base `d5333c5f2`, uncommitted `telos-semantic/src/impls.rs`, `traits.rs`, `trait_dispatch.rs`, `telos-observability/src/metric.rs`).

## Problem and baseline

`ConformanceIndex::query_exact` and `query_target` scanned every eligible contribution in `self.iter()`, and `remove` / `remove_source` scanned `self.iter()` to discover heads. `resolve_trait_evidenced_candidates` scanned every surface in `TraitSurfaceTable` before filtering by `(selector, side)`.

## Implemented change

- Added `ConformanceSecondary` (`by_trait`, `by_trait_target`, `by_target`, `by_impl`, `by_module`) per frozen/local layer on `ConformanceIndex` in [impls.rs](../../../../telos-semantic/src/impls.rs), preserving exact layered `(parent.frozen, parent.local, self.frozen, self.local)` order in `query_exact` and `query_target`, `O(1)` local `remove`/`remove_source`, and conservative `by_trait` / full-scan fallback for unclassified heads. Kept `query_exact_reference` under `#[cfg(test)]`.
- Added `SelectorRequirementBucket` per layer on `TraitSurfaceTable` in [traits.rs](../../../../telos-semantic/src/traits.rs) (`requirements_for_selector`) and updated `resolve_trait_evidenced_candidates` in [trait_dispatch.rs](../../../../telos-semantic/src/trait_dispatch.rs) to examine only matching trait surfaces.
- Verified opt.semantic.open-world-candidate-buckets bucket authority (`TraitDispatchIndex::bucket_fingerprint` distinguishes empty and populated buckets; `ConformanceCandidateCatalog` remains `SessionOnly`).
- Added `PerfCounter` variants (`ConformanceBucketReads`, `ConformanceContributionsExamined`, `TraitSurfacesExamined`).

## Verification

- `RUSTFLAGS='' cargo test -p telos-semantic --features perf-observability --lib conformance_index_differential_and_scaling_parity` — **1 passed** (`examined_10 == examined_1000 <= 2`, matches `query_exact_reference`).
- `RUSTFLAGS='' cargo test -p telos-semantic --features perf-observability --lib trait_selector_index_scales_independent_of_unrelated_traits` — **1 passed** (`examined_10 == examined_1000 == 1`).
- `RUSTFLAGS='' cargo test -p telos-semantic --lib trait_dispatch_bucket_fingerprint_distinguishes_empty_and_populated_buckets` — **1 passed**.
- `RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::algebraic_realization` — **3 passed**; `incremental::db` — **14 passed**.
- Broader `semantic::impls` (125/129) and `semantic::dispatch` (84/85) had 4 + 1 pre-existing baseline failures unrelated to indexing.

No release timing or package-level benchmark (G3 / opt.compile.qualification-baseline) was measured.

## Remaining risks and follow-up

- Persistent cross-process promotion of `ConformanceCandidateCatalog` remains `SessionOnly` pending opt.compile.pre-provider-query-gates pre-provider gates.
