# Semantic source index — borrow complete identities during stable sorting

Date: 2026-12-12
Subplan: [Ticket 27](../../plans/compiler-optimization-next/27-borrow-source-identities-during-sort.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt26-27-source-integration.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt26-27-source-integration.log), [opt26-27-source-unit.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt26-27-source-unit.log).

## Problem and implemented change

Stable sort constructed owned SourceSiteId keys repeatedly. `telos-semantic/src/source_index/occurrence.rs::OccurrenceIndex::new` and `source_index/mod.rs::expression_products` compare borrowed full identities, preserving range start/length and kind/role priority as applicable, stable sort and interval generation. Remove per-comparison identity cloning, not necessary comparisons/moves.

## Verification and measurements

Focused occurrence sort oracle passed: owned sort key only 62.179 ms vs borrowed sort plus interval build 19.339 ms (single asymmetric debug comparison, ~3.22x conservative; no isolated expression timing). Combined integration 49/51 passed; explicit annotation truth and projected data component target failed; unchanged-baseline status unproven. Source index units 2/2. Do not report broad parity complete.

Reproduce: `cargo test -p telos-semantic --test semantic optimization_borrowed_occurrence_sort_matches_owned_keys -- --nocapture`; broader `cargo test -p telos-semantic --test semantic source_index -- --nocapture`.

## Remaining gates

Expression-specific parity/measurement, two integration failures, allocation census and release. No whole-stage timing attribution.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
