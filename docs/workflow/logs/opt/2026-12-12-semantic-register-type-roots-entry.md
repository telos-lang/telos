# Semantic artifact export — register type roots with one tree search

Date: 2026-12-12
Subplan: [Ticket 25](../../plans/optimization/compiler/incremental/25-register-type-roots-with-one-tree-search.md)
Status: MEASURED_VERIFIED (matched real-dependency debug qualification; release and remaining gates open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [opt25-entry.log](results/debug-2026-12-12/opt25-entry.log), [opt25-scale.log](results/debug-2026-12-12/opt25-scale.log), [opt25-26-recheck.log](results/debug-2026-12-12/opt25-26-recheck.log).

## Problem and implemented change

`telos-semantic/src/types/artifact.rs::TypeExportContext::register_root` used get then insert on absent root. Replace with BTreeMap entry; preserve lineage then closed-graph rejection, equal repeated root idempotence, conflicting duplicate error and ordered keys. Occupied error clones equivalent structural key only on failure.

## Verification and measurements

100000 unique roots, five paired debug median 509.395→265.314 ms (1.92x, 47.9% reduction). No key clone/setup in timed region. Differential checks exact error precedence, root map, duplicates, foreign lineage and encoded graph bytes; focused test and recheck passed.

Reproduce: `cargo test -p telos-semantic --lib optimization_root_entry_preserves_error_precedence_and_graph_bytes`; `cargo test -p telos-semantic --lib optimization_root_entry_debug_scale -- --ignored --nocapture`.

## Remaining gates

Production projection stage attribution, non-unique workloads, full graph export and release. Current worktree has baseline shim; no general tuple certification.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence is archived locally under results/debug-2026-12-12; the originating sibling optimization worktree is preserved.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. The subsequent matched qualification temporarily applied the same shim and verified its restoration. The unmodified baseline still requires reconciliation; no Stable Tuples fix is claimed.

## Matched package qualification — follow-up

The package writer now records a dedicated root-registration phase, with a perf-observability-only original get/insert reference path. Restoring the original projection scans gives 756.801 ms root registration versus 439.761 ms optimized across three packages (41.9% lower); the all-scan reference gives 760.827 ms. Root registration is nested in compiler projection; do not add its saving to the 22.9% combined projection reduction.

All eight matched checks succeeded. Module world, semantic world, query image, executable and attribute sections are byte-identical in the second paired comparison; Testkit and Hypothesis runtime METADATA still differ, including prior reference-arm container variability. This remains an open full-container determinism gate, not an established regression from root registration.

Remaining: allocation-budget and broad export qualification, full metadata determinism and release.

See [combined qualification](2026-12-12-compiler-matched-dependency-qualification.md), [raw qualification report](results/debug-2026-12-12/qualification/README.md), [detailed samples](results/debug-2026-12-12/qualification/dependency-control/samples.json), and [repeat samples](results/debug-2026-12-12/qualification/dependency-repeat/samples.json). This follow-up supersedes the earlier status and completed gates above.
