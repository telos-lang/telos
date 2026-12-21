# Semantic lowering — skip empty formal binding attachments

Date: 2026-12-12
Subplan: [Ticket 28](../../plans/optimization/compiler/incremental/28-skip-empty-formal-binding-attachments.md)
Status: MEASURED_VERIFIED (matched real-dependency debug qualification; release and remaining gates open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt28-23-join.log](results/debug-2026-12-12/opt28-23-join.log), [opt28-23-recheck.log](results/debug-2026-12-12/opt28-23-recheck.log).

## Problem and implemented change

Empty formal-binding maps cannot emit declaration or occurrence writes but previously scanned every occurrence. `telos-core/src/modules/semantic_lowering.rs::project_module_lowering_with_source_analyses_and_wrappers` continues immediately for empty attachments, before constructing the map/index. No index built solely for empty attachments.

## Verification and measurements

Joint discriminator: 4096 occurrence rows, 64 attachment maps, 16 empty. Original empty subset 40.538 ms in recheck (65536 occurrence visits eliminated). All empty results exact empty; shared ordered join oracle passed. Historical discovery (not candidate timing) counted 355 empty attachments, 254663 target lookups and zero writes across three dependencies. Do not add this saving again to Ticket 23 joint measurement.

Reproduce: `cargo test -p telos-core --lib optimization_binding_join_preserves_order_and_empty_inputs -- --nocapture`.

## Remaining gates

Actual lowering wall attribution, full source-free/runtime lowering and release. Combined index and skip tested together; no independent candidate empty-loop timing.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence is archived locally under results/debug-2026-12-12; the originating sibling optimization worktree is preserved.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. The subsequent matched qualification temporarily applied the same shim and verified its restoration. The unmodified baseline still requires reconciliation; no Stable Tuples fix is claimed.

## Matched package qualification — follow-up

The production attachment stream now filters empty maps before peeking for the Ticket 23 index-amortization decision; zero nonempty attachments never trigger an index or scan. The original scan path remains available only in perf-observability builds for comparison.

The joint Ticket 28/23 reference path performs 541,502 target lookups versus 23,878 optimized, with 4,447 occurrence writes in both arms. Final synthetic recheck attributes 40.503 ms of the original 172.985 ms to empty scans; the combined optimized join takes 18.630 ms including construction. No separate production timing for the empty guard was collected; do not sum this gain with Ticket 23.

All eight matched dependency checks succeeded. Remaining: isolated empty-guard production attribution if needed, allocation budgets, full-workspace and release certification.

See [combined qualification](2026-12-12-compiler-matched-dependency-qualification.md), [raw qualification report](results/debug-2026-12-12/qualification/README.md), [detailed samples](results/debug-2026-12-12/qualification/dependency-control/samples.json), and [repeat samples](results/debug-2026-12-12/qualification/dependency-repeat/samples.json). This follow-up supersedes the earlier status and completed gates above.
