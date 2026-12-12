# Semantic source index — collect type targets once per module

Date: 2026-12-12
Subplan: [Ticket 26](../../plans/compiler-optimization-next/26-collect-source-type-targets-once.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt25-26-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt25-26-recheck.log), [opt26-27-source-unit.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt26-27-source-unit.log), [opt26-27-source-integration.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt26-27-source-integration.log).

## Problem and implemented change

Independent helpers traverse the same source and linked resolver for nominal references, projections and generic parameter sites; conformance lookup repeated the walk. `telos-semantic/src/source_index/builder.rs` introduces `SourceTypeTargets` and `collect_source_type_targets`; `session.rs::build_source_semantic_index` lazily shares one collection per module, publishes maps for rebuilt modules, retains separate wrapper helpers for callers. Scope is fixed source and linked authority; no cross-revision caching.

## Verification and measurements

128 generated classes; resolver calls 768→256; three walks 2.861 ms vs one 0.182 ms (single debug measurement; 15.7x timing, 3x deterministic calls). All three maps match independent wrapper calls, with nonempty nominal output. Two source-index unit regressions passed. Combined integration 49/51 passed; failures: explicit annotation truth and projected data component target. Their unchanged-baseline status is unproven. Focused collector test passed; do not claim whole source-index certification.

Reproduce: `cargo test -p telos-semantic --lib optimization_source_type_targets_single_walk_matches_three -- --nocapture`; `cargo test -p telos-semantic --test semantic source_index -- --nocapture`.

## Remaining gates

Resolve/establish baseline for two failures, richer projection/generic/impl fixtures, resolver side-effect audit and actual module-build attribution; release. Timing is isolated and single-sample.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
