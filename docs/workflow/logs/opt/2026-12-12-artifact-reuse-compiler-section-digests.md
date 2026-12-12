# Package projection — reuse compiler section digests

Date: 2026-12-12
Subplan: [Ticket 13](../../plans/compiler-optimization-next/13-project-and-assemble-packages-once.md)
Status: MEASURED_VERIFIED (focused slice only; broader qualification remains open)
Source: separate `perf/compiler-optimization` worktree, HEAD `2419e4ca65bba68a88b657090739bd1ab9ddcf40` plus uncommitted implementation; not a claim that code is merged into `feat/const-data`.
Evidence: [ticket-13.md](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/ticket-13.md), [opt13-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-scale.log), [opt13-probe-scale.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-probe-scale.log), [opt13-digest-probe.rs](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-digest-probe.rs), [opt13-parity-class.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-parity-class.log), [opt13-module-function-parity.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-module-function-parity.log), [opt13-build.log](../../../../../compiler-optimization/docs/workflow/plans/compiler-optimization-next/evidence/debug-2026-12-12/opt13-build.log).

## Problem and implemented change

Compiler identity derivation and container header repeated four domain hashes over identical section buffers. `telos-core/src/modules/package_artifact.rs`: `CompilerSectionDigests` carries exact digests of module world, semantic world, query image and metadata through `project_converged_package` to `build_container`. Do not reuse across identity retry. Directory and whole-artifact hashes and final parse unchanged.

## Verification and measurements

Seven alternating pairs on pinned Universe, independent extracted debug helper. 8→4 hashes; bytes hashed 61337486→30668743; median 34.599125→17.198917 ms, 2.01x. In-crate median 34.733291→17.300167 ms. Identical digest tuple in every pair. These are hash-only, not full writer times.

Production test independently recomputed digests and reassembled identical container bytes; public identity/summary and documentation None/All parity passed. Reproduce: `cargo test -p telos-core --lib --features perf-observability compiler_section_digest_debug_scale -- --ignored --nocapture`; `cargo test -p telos-core --lib --features perf-observability converged_package_projection_preserves_bytes -- --nocapture`.

## Remaining gates

Full executable attachment, identity retry, catalogs/attributes/dependencies, first rejection, release. Initial module-function fixture failed API declaration shape before assembly (baseline status unproven); exported documented class fixture passed. Scoped shim used. Other ticket 13 slices remain open.

## Qualification environment and provenance

Debug development runs on the connected Mac, shared target directory `$HOME/telos-perf-targets/archon-perf-observability-debug`. Concurrent compiler/tuple work may affect timings. Pinned Universe where used: SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`, 42,979,149 bytes. Full release, quiet-host and cross-ticket integration certification are not claimed. Raw evidence links point to the sibling optimization worktree; preserve that evidence when integrating.

Baseline semantic compile issue: two missing data_semantics arguments in checked_body_roundtrip.rs; prior focused builds used None as a temporary shim, not a semantic fix. At log collection the optimization worktree again contains those two edits; do not treat it as a clean reconciled baseline.
