# Semantic lowering — index binding occurrences by exact source site

Date: 2026-12-12
Subplan: [Ticket 23](../../plans/compiler-optimization-next/23-join-lowering-bindings-by-source-site.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt28-23-join.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt28-23-join.log), [opt28-23-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt28-23-recheck.log).

## Problem and implemented change

Each nonempty attachment repeatedly resolved the same module occurrence targets. `telos-core/src/modules/semantic_lowering.rs` adds `BindingOccurrenceIndex`, `index_binding_occurrences`, `ordered_binding_occurrences`; lazily build one map per module and gather matching exact target sites. Preserve original occurrence ordinal and last-write range collisions by sorting gathered rows; keep callable-local declaration writes and missing target behavior. Ticket 28 skips empty maps separately.

## Verification and measurements

Joint 4096-occurrence / 64-attachment discriminator: 172.496→17.718 ms initial, 174.293→18.396 ms recheck (including construction, ~9.47x). Recheck original split 40.538 ms empty + 133.755 ms nonempty. Compared ordered tuples for every attachment, including empty, missing target, repeated range and multiple targets. Both runs passed. Joint win includes Ticket 28, not additive.

Reproduce: `cargo test -p telos-core --lib optimization_binding_join_preserves_order_and_empty_inputs -- --nocapture`.

## Remaining gates

Actual package lowering, collision/owner coverage, allocation and release. No end-to-end compiler latency claim.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
