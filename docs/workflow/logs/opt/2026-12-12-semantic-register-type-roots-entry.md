# Semantic artifact export — register type roots with one tree search

Date: 2026-12-12
Subplan: [Ticket 25](../../plans/compiler-optimization-next/25-register-type-roots-with-one-tree-search.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt25-entry.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt25-entry.log), [opt25-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt25-scale.log), [opt25-26-recheck.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt25-26-recheck.log).

## Problem and implemented change

`telos-semantic/src/types/artifact.rs::TypeExportContext::register_root` used get then insert on absent root. Replace with BTreeMap entry; preserve lineage then closed-graph rejection, equal repeated root idempotence, conflicting duplicate error and ordered keys. Occupied error clones equivalent structural key only on failure.

## Verification and measurements

100000 unique roots, five paired debug median 509.395→265.314 ms (1.92x, 47.9% reduction). No key clone/setup in timed region. Differential checks exact error precedence, root map, duplicates, foreign lineage and encoded graph bytes; focused test and recheck passed.

Reproduce: `cargo test -p telos-semantic --lib optimization_root_entry_preserves_error_precedence_and_graph_bytes`; `cargo test -p telos-semantic --lib optimization_root_entry_debug_scale -- --ignored --nocapture`.

## Remaining gates

Production projection stage attribution, non-unique workloads, full graph export and release. Current worktree has baseline shim; no general tuple certification.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
