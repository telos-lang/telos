# Semantic lowering — skip empty formal binding attachments

Date: 2026-12-12
Subplan: [Ticket 28](../../plans/compiler-optimization-next/28-skip-empty-formal-binding-attachments.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt28-23-join.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt28-23-join.log), [opt28-23-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt28-23-recheck.log).

## Problem and implemented change

Empty formal-binding maps cannot emit declaration or occurrence writes but previously scanned every occurrence. `telos-core/src/modules/semantic_lowering.rs::project_module_lowering_with_source_analyses_and_wrappers` continues immediately for empty attachments, before constructing the map/index. No index built solely for empty attachments.

## Verification and measurements

Joint discriminator: 4096 occurrence rows, 64 attachment maps, 16 empty. Original empty subset 40.538 ms in recheck (65536 occurrence visits eliminated). All empty results exact empty; shared ordered join oracle passed. Historical discovery (not candidate timing) counted 355 empty attachments, 254663 target lookups and zero writes across three dependencies. Do not add this saving again to Ticket 23 joint measurement.

Reproduce: `cargo test -p telos-core --lib optimization_binding_join_preserves_order_and_empty_inputs -- --nocapture`.

## Remaining gates

Actual lowering wall attribution, full source-free/runtime lowering and release. Combined index and skip tested together; no independent candidate empty-loop timing.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
